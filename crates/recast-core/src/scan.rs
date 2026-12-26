//! Run one rewrite over every file a walk found, and fold the results into
//! a [`Plan`].

use std::os::unix::ffi::OsStrExt;
use std::path::PathBuf;

use tracing::{debug, trace};

use crate::candidate::{Candidate, ReadLimits, ResultLimit};
use crate::digest::DigestBuilder;
use crate::error::{Error, Result};
use crate::near_miss::{Scope, find_near_misses};
use crate::plan::{FileChange, Plan, PlanOptions, PlanOutcome, check_match_counts};
use crate::rewrite::RewriteOutcome;
use crate::skipped::{SkippedFile, SkippedFiles};
use crate::walker::{Found, FoundFile};

/// One file or folder the walk turned up. `content` stands for exactly the
/// bytes the planner read, and `change` comes from that same read:
/// validating one read and writing from another would leave the gap the
/// digest exists to close.
pub(crate) struct Scanned {
    path: PathBuf,
    link_target: Option<PathBuf>,
    content: Vec<u8>,
    skipped: Option<SkippedFile>,
    change: Option<FileChange>,
}

/// How much one part of a run found over all files, and has to find.
pub(crate) struct PartCount {
    pub place: String,
    pub found: usize,
    pub required: usize,
}

/// The files of one run, shared by every way of rewriting.
pub(crate) struct Scan<'a, F> {
    found: Found<F>,
    opts: &'a PlanOptions,
    limits: ReadLimits,
    changed: ResultLimit,
}

impl<'a, F> Scan<'a, F> {
    pub(crate) fn new(found: Found<F>, opts: &'a PlanOptions) -> Result<Self> {
        debug!(files_scanned = found.files.len(), "walk completed");
        let limits = opts.read_limits();
        let changed = ResultLimit::new(opts.max_files);
        Ok(Self { found: limits.check(found)?, opts, limits, changed })
    }

    pub(crate) fn files(&self) -> &[F] {
        &self.found.files
    }

    /// Read `file` and rewrite its text. A result that is no different, or
    /// that breaks the syntax, is not a change.
    pub(crate) fn process(
        &self,
        file: &FoundFile,
        rewrite: impl FnOnce(&str) -> Result<RewriteOutcome>,
    ) -> Result<Scanned> {
        let path = file.path.clone();
        let link_target = file.link_target();
        let unchanged = |content, skipped| {
            Ok(Scanned {
                path: path.clone(),
                link_target: link_target.clone(),
                content,
                skipped,
                change: None,
            })
        };
        let (before, content, hard_links) = match self.limits.read(file)? {
            Candidate::Text { text, content, hard_links } => (text, content, hard_links),
            Candidate::Skipped { file, content } => return unchanged(content, Some(file)),
        };
        let RewriteOutcome { after, matches } =
            rewrite(&before).map_err(|error| error.in_file(&path))?;
        if matches == 0 || after == before {
            return unchanged(content, None);
        }
        trace!(path = %path.display(), matches, "file would change");
        if hard_links > 1 && !self.opts.split_hard_links {
            return Err(Error::HardLinked { path, links: hard_links });
        }

        #[cfg(feature = "structural")]
        if !self.opts.allow_syntax_errors {
            crate::structural::guard_syntax(&path, &before, &after)?;
        }

        let change = FileChange {
            path: path.clone(),
            link_target: link_target.clone(),
            matches,
            before,
            after,
        };
        let change = self.changed.admit(change);
        Ok(Scanned { path, link_target, content, skipped: None, change })
    }

    /// Fold the results into a [`Plan`]. The match-count guard runs before
    /// the zero-match classification, so a pattern that matched nothing is
    /// a [`TooFewMatches`](crate::Error::TooFewMatches) violation unless the
    /// caller opted in with `at_least = Some(0)` or disabled the guard with
    /// `None`. `scopes` says what to look for again if nothing matched.
    pub(crate) fn finish(
        self,
        results: Vec<Result<Scanned>>,
        digest: DigestBuilder,
        scopes: impl FnOnce(&[F]) -> Vec<Scope<'_>>,
    ) -> Result<Plan> {
        self.finish_parts(results, digest, &[], scopes)
    }

    /// Like [`Scan::finish`], and refuse a run in which one of `parts` found
    /// too little. `scopes` gives one scope for each part, in the same order.
    pub(crate) fn finish_parts(
        mut self,
        results: Vec<Result<Scanned>>,
        mut digest: DigestBuilder,
        parts: &[PartCount],
        scopes: impl FnOnce(&[F]) -> Vec<Scope<'_>>,
    ) -> Result<Plan> {
        let files_scanned = results.len();
        let mut scanned = results.into_iter().collect::<Result<Vec<Scanned>>>()?;
        self.changed.check()?;
        let some_searched = scanned.iter().any(|file| file.skipped.is_none());
        for folder in self.found.take_skipped()? {
            let path = folder.path.clone();
            scanned.push(Scanned {
                path,
                link_target: None,
                content: vec![],
                skipped: Some(folder),
                change: None,
            });
        }

        // Every candidate goes in, matched or not, in a stable order. A
        // file that matched nothing at preview time and gains a match later
        // is the case that a changed-files-only digest would wave through,
        // and it is the one that never appeared in the reviewed diff. A
        // skipped file goes in with its reason, so that one which can be
        // read by the time of the apply does not pass unseen.
        scanned.sort_by(|a, b| a.path.cmp(&b.path));
        digest.field("candidates", &(scanned.len() as u64).to_le_bytes());
        for candidate in &scanned {
            digest.field("path", candidate.path.as_os_str().as_bytes());
            // A link can be turned to another file with the same text.
            if let Some(target) = &candidate.link_target {
                digest.field("link_target", target.as_os_str().as_bytes());
            }
            if let Some(file) = &candidate.skipped {
                digest.field("skipped", &[file.reason as u8]);
            }
            digest.field("content", &candidate.content);
        }
        let digest = digest.finish();

        let mut changes = Vec::new();
        let mut skipped = Vec::new();
        for candidate in scanned {
            changes.extend(candidate.change);
            skipped.extend(candidate.skipped);
        }
        let skipped = SkippedFiles::new(skipped);
        let total_matches: usize = changes.iter().map(|change: &FileChange| change.matches).sum();
        debug!(files_changed = changes.len(), total_matches, %digest, "rewrite plan ready");

        let short = parts.iter().enumerate().find(|(_, part)| part.found < part.required);
        let counts = match short {
            Some((_, part)) => check_match_counts(part.found, Some(part.required), None),
            None => check_match_counts(total_matches, self.opts.at_least, self.opts.at_most),
        };
        counts.map_err(|err| {
            let err = err.with_skipped(&skipped).with_near_misses(|| {
                let mut scopes = scopes(self.files());
                if let Some((index, _)) = short {
                    scopes = vec![scopes.swap_remove(index)];
                }
                find_near_misses(scopes, &self.opts.walk_options, self.limits)
            });
            match short {
                Some((_, part)) => err.in_place(&part.place),
                None => err,
            }
        })?;
        let outcome = match (total_matches, some_searched) {
            (1.., _) => PlanOutcome::Changes,
            (0, true) => PlanOutcome::AlreadyApplied,
            (0, false) => PlanOutcome::NothingSearched,
        };
        let unmatched_names = vec![];
        Ok(Plan {
            changes,
            total_matches,
            files_scanned,
            outcome,
            unmatched_names,
            skipped,
            digest,
        })
    }
}

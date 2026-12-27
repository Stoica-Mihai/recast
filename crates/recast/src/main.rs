mod batch_file;
mod completion;
mod failure;
#[cfg(not(feature = "script"))]
mod without_script;
#[cfg(not(feature = "structural"))]
mod without_structural;

use std::io::{self, Read, Write};
use std::path::PathBuf;
use std::process::ExitCode;

use anyhow::{Context, Result};
use clap::{ArgAction, Args, Parser};
use clap_complete::Shell;
use failure::CliError;
use recast_core::json::ErrorType;
use recast_core::{
    CompiledPattern, DEFAULT_MAX_FILES, DEFAULT_MAX_SCAN, Error as CoreError, NamesFound,
    NearPatterns, PatternOptions, Plan, PlanDigest, PlanOptions, PlanOutcome, Remedy, RenameMap,
    SearchOptions, SearchPlan, SkipReason, SkippedFile, SkippedFiles, WalkOptions, WorkspaceLock,
    acquire_workspace_lock_for_paths, apply_changes, build_pool, check_match_counts, json,
    plan_batch, plan_rename, plan_rewrite, plan_search, rewrite_text,
};
#[cfg(feature = "structural")]
use recast_core::{
    Language, compile_friendly_query, plan_structural_rewrite, plan_structural_search,
    structural_rewrite,
};
#[cfg(feature = "script")]
use recast_core::{ScriptRewriter, plan_rewrite_scripted, rewrite_text_scripted};
#[cfg(not(feature = "script"))]
use without_script::{ScriptRewriter, plan_rewrite_scripted, rewrite_text_scripted};
#[cfg(not(feature = "structural"))]
use without_structural::{
    Language, compile_friendly_query, plan_structural_rewrite, plan_structural_search,
    structural_rewrite,
};

const EXIT_OK: u8 = 0;
const EXIT_CHECK_WOULD_CHANGE: u8 = 1;
const EXIT_GUARD_VIOLATED: u8 = 2;
const EXIT_INTERNAL: u8 = 3;

/// `--diff` / `--json` / `--quiet` / `--verbose`. Anything that
/// controls *how* we print, not *what* we plan.
#[derive(Debug, Args)]
pub(crate) struct OutputOptions {
    /// Show unified diff per file (default when --apply absent).
    #[arg(long, action = ArgAction::SetTrue)]
    diff: bool,

    /// Emit machine-readable JSON summary on stdout.
    #[arg(long, action = ArgAction::SetTrue)]
    json: bool,

    /// With --json, print at most N bytes of diff (default 32768). Every
    /// file is still listed, and diffs_truncated says when some diff was
    /// cut or left out. 0 leaves out all of them. An apply with --expect
    /// prints no diff unless this is given.
    #[arg(long, value_name = "N")]
    max_diff_bytes: Option<usize>,

    /// Suppress diff body; print only the summary.
    #[arg(long, action = ArgAction::SetTrue)]
    quiet: bool,

    /// Per-file timing and counters.
    #[arg(short = 'v', long, action = ArgAction::SetTrue)]
    verbose: bool,
}

impl OutputOptions {
    /// The limit for the diffs that the caller set. --quiet is a limit of 0.
    fn given_diff_bytes(&self) -> Option<usize> {
        if self.quiet { Some(0) } else { self.max_diff_bytes }
    }
}

/// The limits of a run and the guards that stop it.
#[derive(Debug, Args)]
pub(crate) struct GuardOptions {
    /// Require at least N matches across all files (default 1). 0 disables
    /// the guard.
    #[arg(long, value_name = "N")]
    at_least: Option<usize>,

    /// Require at most N matches (default unbounded).
    #[arg(long, value_name = "N")]
    at_most: Option<usize>,

    /// Skip the convergence (idempotency) check.
    #[arg(long, action = ArgAction::SetTrue)]
    allow_non_convergent: bool,

    /// Skip the syntax-regression guard. By default a rewrite whose
    /// output introduces new tree-sitter parse errors (in a file whose
    /// extension maps to a compiled grammar) is rejected.
    #[arg(long, action = ArgAction::SetTrue)]
    allow_syntax_errors: bool,

    /// Rewrite a file that has other hard links. It becomes a file of its
    /// own, and the other links keep the old text. By default such a file
    /// stops the run.
    #[arg(long, action = ArgAction::SetTrue)]
    split_hard_links: bool,

    /// Skip files larger than N bytes (default 10485760).
    #[arg(long, value_name = "N", default_value_t = 10 * 1024 * 1024)]
    max_bytes: u64,

    /// Refuse runs that would change more than N files (default 1000). With
    /// --search, refuse runs that find matches in more than N files.
    #[arg(long, value_name = "N", default_value_t = DEFAULT_MAX_FILES)]
    max_files: usize,

    /// Refuse runs that would read more than N files (default 100000).
    #[arg(long, value_name = "N", default_value_t = DEFAULT_MAX_SCAN)]
    max_scan: usize,

    /// Stop on a file that is not UTF-8 text, too large or unreadable. By
    /// default such a file is skipped and reported. Binary files never stop
    /// a run.
    #[arg(long, action = ArgAction::SetTrue)]
    strict: bool,

    /// Only proceed if the plan's digest equals DIGEST. Preview prints
    /// one; passing it back on `--apply` refuses if anything in scope
    /// changed since, so what lands is what was reviewed. Takes the
    /// full 64-character digest - the short form is for reading.
    #[arg(long, value_name = "DIGEST")]
    expect: Option<String>,
}

/// `--lang` / `--query` / `--ast`. Structural-mode dispatch.
#[derive(Debug, Args)]
pub(crate) struct StructuralCli {
    /// Structural mode: tree-sitter language to parse with (rust, ts, tsx,
    /// js, python, bash, go, json, markdown). Requires `--query` or
    /// `--ast`. Reads only the files of this language, unless `--type`
    /// names others. In this mode the positional PATTERN is ignored;
    /// REPLACEMENT is used as the template (with `$name` / `${name}`
    /// capture substitutions).
    #[arg(long, value_name = "LANG", requires = "query")]
    lang: Option<String>,

    /// Tree-sitter S-expression query (structural mode). The capture
    /// named `@root` (or, absent that, the outermost capture in each
    /// match) defines the byte range to replace.
    #[arg(long, value_name = "QUERY", requires = "lang", conflicts_with = "ast_pattern")]
    query: Option<String>,

    /// Friendly structural pattern written in the target language with
    /// `$NAME` placeholders (compiled to a tree-sitter query). Use
    /// either `--query` or `--ast` with `--lang`, not both.
    #[arg(long = "ast", value_name = "PATTERN", requires = "lang", conflicts_with = "query")]
    ast_pattern: Option<String>,

    /// Structural mode: extend each match backward over the `#[attr]`,
    /// `///` and `/** */` directly above it, so deleting an item also
    /// removes its attributes and docs instead of orphaning them. What is
    /// above a blank line stays, and so do `//!`, `/*! */` and plain
    /// comments.
    #[arg(long, requires = "lang", action = ArgAction::SetTrue)]
    include_leading_attrs: bool,
}

#[derive(Debug, Parser)]
#[command(
    name = "recast",
    about = "Safe, rollback-capable, transparent multi-file text rewrites.",
    version,
    override_usage = "recast [OPTIONS] <PATTERN> [REPLACEMENT] [PATHS]..."
)]
pub(crate) struct Cli {
    /// Regex pattern, with lookaround. Multi-line by default. Use --literal for
    /// plain-string matching.
    #[arg(required_unless_present_any = ["completions", "search", "rename", "batch"])]
    pattern: Option<String>,

    /// Replacement template. $1, $2, ${name} interpolated unless --literal
    /// is set.
    #[arg(required_unless_present_any = ["completions", "search", "rename", "batch"])]
    replacement: Option<String>,

    /// Paths or globs to scan. Defaults to the current directory if omitted.
    /// Quote a glob, such as 'src/**/*.rs'. .gitignore respected by default.
    paths: Vec<String>,

    #[command(flatten)]
    output: OutputOptions,

    /// Atomically write the changes.
    #[arg(long, action = ArgAction::SetTrue, conflicts_with_all = ["check"])]
    apply: bool,

    /// Exit non-zero if any file would change. Writes nothing, and prints
    /// only the files that were skipped.
    #[arg(long, action = ArgAction::SetTrue, conflicts_with_all = ["apply"])]
    check: bool,

    /// Find matches and report locations (file:line:col:snippet) without rewriting.
    /// Compatible with --json, --quiet, --verbose, --type, all filter flags, and
    /// structural --lang/--query/--ast.
    #[arg(long, action = ArgAction::SetTrue, conflicts_with_all = ["apply", "check", "script", "stdin"])]
    search: bool,

    #[command(flatten)]
    guard: GuardOptions,

    /// Include hidden files. .git, .hg, .jj and .svn stay out unless a path
    /// names something inside.
    #[arg(long, action = ArgAction::SetTrue)]
    hidden: bool,

    /// Disable .gitignore filtering.
    #[arg(long, action = ArgAction::SetTrue)]
    no_ignore: bool,

    /// Only files of this type (e.g. `rust`, `js`, `py`). Mirrors ripgrep
    /// `--type`. Repeatable.
    #[arg(short = 't', long = "type", value_name = "LANG", action = ArgAction::Append)]
    type_: Vec<String>,

    /// Exclude files of this type. Repeatable.
    #[arg(short = 'T', long = "type-not", value_name = "LANG", action = ArgAction::Append)]
    type_not: Vec<String>,

    /// Include/exclude glob (`!pattern` to exclude). Repeatable. A glob is
    /// matched relative to each path argument, not to the working
    /// directory. A file that is itself a path argument is always searched.
    #[arg(short = 'g', long = "glob", value_name = "GLOB", action = ArgAction::Append)]
    glob: Vec<String>,

    /// Treat pattern and replacement as literal strings.
    #[arg(short = 'L', long, action = ArgAction::SetTrue)]
    literal: bool,

    /// Rename OLD to NEW. Repeatable. Every rename lands in a single
    /// pass, so dependent renames can't feed each other the way two
    /// separate invocations would. Names match as whole words and are
    /// taken literally, not as regexes. PATTERN / REPLACEMENT are not
    /// used in this mode.
    #[arg(
        long,
        value_name = "OLD=NEW",
        action = ArgAction::Append,
        conflicts_with_all = ["script", "lang", "search", "literal", "word", "ignore_case", "single_line"]
    )]
    rename: Vec<String>,

    /// Make the changes that a JSON file lists, in one preview and one
    /// apply: renames that differ per path scope, and several edits at
    /// once. Each rule and each edit is evaluated against the same
    /// original snapshot, so they never feed each other and their order
    /// does not matter. Each has to match.
    ///
    /// {"rewrites":[{"paths":["src/glob.rs"],
    ///               "rename":{"Outcome":"GlobOutcome"}},
    ///              {"paths":["src"],
    ///               "edits":[{"pattern":"foo\\((\\w+)\\)",
    ///                         "replacement":"bar($1)"}]}]}
    ///
    /// An edit can also have literal, word, ignore_case,
    /// allow_non_convergent and at_least.
    #[arg(
        long,
        value_name = "FILE",
        conflicts_with_all = ["script", "lang", "search", "rename", "literal", "word", "ignore_case", "single_line"]
    )]
    batch: Option<PathBuf>,

    /// Match whole words only. Wraps the pattern as
    /// `\b{start-half}(?:PATTERN)\b{end-half}` - the same semantics as
    /// `rg --word-regexp`, so a pattern whose own edges are not word
    /// characters stays matchable. Not available in structural mode.
    #[arg(short = 'w', long, action = ArgAction::SetTrue, conflicts_with = "lang")]
    word: bool,

    /// Case-insensitive matching.
    #[arg(short = 'i', long, action = ArgAction::SetTrue)]
    ignore_case: bool,

    /// Disable implicit (?s) - make `.` not match \n.
    #[arg(short = 's', long, action = ArgAction::SetTrue)]
    single_line: bool,

    /// Worker threads (default = num CPUs).
    #[arg(long, value_name = "N")]
    threads: Option<usize>,

    /// Read input from stdin, rewrite once, write to stdout. Skips the
    /// walker, commit phase, and convergence check - single-buffer.
    /// Match-count guard still applies.
    #[arg(long, action = ArgAction::SetTrue, conflicts_with_all = ["apply", "check", "json"])]
    stdin: bool,

    /// Rhai script file run per regex match; its return value becomes
    /// the replacement. The positional REPLACEMENT argument is still
    /// required (pass any placeholder, e.g. `""`) but its value is
    /// ignored when `--script` is set. Script sees `captures`
    /// (array; index 0 is the full match) and `whole` (full-match
    /// alias - `match` is a Rhai reserved keyword).
    #[arg(long, value_name = "PATH")]
    script: Option<PathBuf>,

    #[command(flatten)]
    structural: StructuralCli,

    /// Skip the workspace lock check. By default `--apply` takes an
    /// exclusive non-blocking lock keyed on the enclosing VCS
    /// checkout, stored in `$XDG_RUNTIME_DIR/recast/`, so two concurrent
    /// rewrites against the same tree don't interleave even when they
    /// name different subdirectories; `--force` bypasses that guard (use
    /// only if you know what you're doing).
    #[arg(long, action = ArgAction::SetTrue)]
    force: bool,

    /// Generate a shell completion script and exit.
    #[arg(long, value_name = "SHELL", value_enum)]
    completions: Option<Shell>,
}

impl Cli {
    fn pattern_options(&self) -> PatternOptions {
        PatternOptions {
            literal: self.literal,
            ignore_case: self.ignore_case,
            single_line: self.single_line,
            word: self.word,
        }
    }

    fn walk_options(&self) -> WalkOptions {
        WalkOptions {
            hidden: self.hidden,
            no_ignore: self.no_ignore,
            follow_symlinks: false,
            types: self.type_.clone(),
            types_not: self.type_not.clone(),
            globs: self.glob.clone(),
            ..WalkOptions::default()
        }
    }

    fn plan_options(&self) -> PlanOptions {
        PlanOptions {
            pattern_options: self.pattern_options(),
            walk_options: self.walk_options(),
            at_least: self.min_matches(),
            at_most: self.guard.at_most,
            allow_non_convergent: self.guard.allow_non_convergent,
            allow_syntax_errors: self.guard.allow_syntax_errors,
            split_hard_links: self.guard.split_hard_links,
            max_bytes: self.guard.max_bytes,
            max_files: self.guard.max_files,
            max_scan: self.guard.max_scan,
            strict: self.guard.strict,
        }
    }

    /// `--at-least` value with the implicit default of 1 applied so the
    /// guard always fires unless the user explicitly passes `0`.
    fn min_matches(&self) -> Option<usize> {
        Some(self.guard.at_least.unwrap_or(1))
    }

    fn search_options(&self) -> SearchOptions {
        SearchOptions {
            pattern_options: self.pattern_options(),
            walk_options: self.walk_options(),
            at_least: self.min_matches(),
            at_most: self.guard.at_most,
            max_bytes: self.guard.max_bytes,
            max_files: self.guard.max_files,
            max_scan: self.guard.max_scan,
            strict: self.guard.strict,
        }
    }

    fn paths_as_pathbufs(&self) -> Vec<PathBuf> {
        self.typed_paths([])
    }

    /// The positionals in `before`, then PATHS. The current directory if
    /// none of them was typed.
    fn typed_paths<const N: usize>(&self, before: [&Option<String>; N]) -> Vec<PathBuf> {
        let paths: Vec<PathBuf> =
            before.into_iter().flatten().chain(&self.paths).map(PathBuf::from).collect();
        if paths.is_empty() { vec![PathBuf::from(".")] } else { paths }
    }

    /// Split each `--rename OLD=NEW` on its first `=`, so a `=` may
    /// appear in NEW.
    fn rename_pairs(&self) -> Result<Vec<(String, String)>> {
        self.rename
            .iter()
            .map(|spec| {
                let (old, new) = spec.split_once('=').ok_or_else(|| {
                    let message = format!("--rename expects OLD=NEW, got `{spec}`");
                    CliError::new(ErrorType::InvalidRenameMap, message)
                })?;
                Ok((old.to_owned(), new.to_owned()))
            })
            .collect()
    }

    /// `--search` with no replacement: clap binds positionals left-to-right
    /// so `pattern` gets the regex and `replacement` gets the first path.
    /// Fold `replacement` (and any further `paths`) back into a path list.
    fn search_paths(&self) -> Vec<PathBuf> {
        self.typed_paths([&self.replacement])
    }

    /// Every positional argument treated as a path. `--rename` takes no
    /// PATTERN / REPLACEMENT but still has those two clap slots in front of
    /// `paths`, so `recast --rename A=B src/` lands `src/` in `pattern`.
    /// Pull all three back together.
    fn positional_paths(&self) -> Vec<PathBuf> {
        self.typed_paths([&self.pattern, &self.replacement])
    }
}

fn main() -> ExitCode {
    init_tracing();
    let code = match Cli::try_parse() {
        Ok(cli) => {
            let as_json = cli.output.json;
            run(cli).unwrap_or_else(|err| failure::report(&err, as_json))
        }
        Err(err) => failure::report_usage(&err, std::env::args_os().skip(1)),
    };
    ExitCode::from(code)
}

/// The error for a call that lacks an argument its mode needs.
fn missing_argument(message: &str) -> CliError {
    CliError::new(ErrorType::InvalidArguments, message)
}

fn init_tracing() {
    #[expect(
        clippy::let_underscore_must_use,
        reason = "only a second call fails, and a run without a log is still a run"
    )]
    let _ = tracing_subscriber::fmt()
        .with_env_filter(
            // Without `RUST_LOG`, or with one that is not valid.
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| tracing_subscriber::EnvFilter::new("warn")),
        )
        .with_writer(io::stderr)
        .try_init();
}

fn run(cli: Cli) -> Result<u8> {
    if let Some(shell) = cli.completions {
        completion::print(shell, &mut io::stdout().lock());
        return Ok(EXIT_OK);
    }

    let _lock_guard = match acquire_workspace_lock_for(&cli) {
        Ok(g) => g,
        Err(err) => return handle_plan_error(err, &cli.output),
    };

    if cli.search {
        return run_search_mode(cli);
    }

    if !cli.rename.is_empty() {
        return run_rename(&cli);
    }

    if cli.batch.is_some() {
        return run_batch(&cli);
    }

    // Resolve structural --query / --ast before constructing the worker
    // pool: a malformed structural CLI should fail without spawning N
    // rayon threads first.
    let structural = resolve_structural(&cli)?;

    let pattern = cli.pattern.as_deref();
    let replacement = cli.replacement.as_deref();

    let script = match &cli.script {
        Some(path) => Some(ScriptRewriter::from_file(path).map_err(anyhow::Error::from)?),
        None => None,
    };

    // Stdin path is single-buffer; no worker pool needed.
    if cli.stdin && structural.is_none() {
        let pattern = pattern.ok_or_else(|| missing_argument("pattern required"))?;
        let replacement = replacement.ok_or_else(|| missing_argument("replacement required"))?;
        return run_stdin(&cli, pattern, replacement, script.as_ref());
    }

    let pool = build_pool(cli.threads).context("configure worker thread pool")?;
    pool.install(|| {
        if let Some((lang, query, template)) = structural.as_ref() {
            return run_structural(&cli, *lang, query, template.as_str());
        }
        let pattern = pattern.ok_or_else(|| missing_argument("pattern required"))?;
        let replacement = replacement.ok_or_else(|| missing_argument("replacement required"))?;
        let paths = cli.paths_as_pathbufs();
        let opts = cli.plan_options();
        let result = match &script {
            Some(s) => plan_rewrite_scripted(pattern, s, &paths, &opts),
            None => plan_rewrite(pattern, replacement, &paths, &opts),
        };
        let plan = match result {
            Ok(plan) => plan,
            Err(err) => return handle_plan_error(err, &cli.output),
        };
        dispatch_plan(&cli, &plan)
    })
}

fn compile_structural_query(cli: &Cli, lang: Language) -> Result<String> {
    if let Some(q) = cli.structural.query.as_deref() {
        Ok(q.to_owned())
    } else if let Some(pat) = cli.structural.ast_pattern.as_deref() {
        compile_friendly_query(lang, pat).map_err(anyhow::Error::from)
    } else {
        Err(missing_argument("--query or --ast required with --lang").into())
    }
}

fn resolve_structural_for_search(cli: &Cli) -> Result<Option<(Language, String)>> {
    let Some(lang_name) = cli.structural.lang.as_deref() else {
        return Ok(None);
    };
    let lang = resolve_lang(lang_name)?;
    let query = compile_structural_query(cli, lang)?;
    Ok(Some((lang, query)))
}

fn resolve_structural(cli: &Cli) -> Result<Option<(Language, String, String)>> {
    let Some((lang, query)) = resolve_structural_for_search(cli)? else {
        return Ok(None);
    };
    let template = cli.replacement.clone().ok_or_else(|| {
        missing_argument("REPLACEMENT positional is the template in structural mode")
    })?;
    Ok(Some((lang, query, template)))
}

fn resolve_lang(name: &str) -> Result<Language> {
    Language::from_name(name).map_err(anyhow::Error::from)
}

fn run_search_mode(cli: Cli) -> Result<u8> {
    let structural = resolve_structural_for_search(&cli)?;
    let paths = cli.search_paths();
    let opts = cli.search_options();
    let pool = build_pool(cli.threads).context("configure worker thread pool")?;
    pool.install(|| {
        if let Some((lang, query)) = structural {
            let plan = match plan_structural_search(lang, &query, &paths, &opts) {
                Ok(p) => p,
                Err(e) => return handle_plan_error(e, &cli.output),
            };
            emit_search_results(&cli.output, &plan)?;
            return Ok(EXIT_OK);
        }
        let pattern = cli
            .pattern
            .as_deref()
            .ok_or_else(|| missing_argument("PATTERN is required for regex search mode"))?;
        let plan = match plan_search(pattern, &paths, &opts) {
            Ok(p) => p,
            Err(e) => return handle_plan_error(e, &cli.output),
        };
        emit_search_results(&cli.output, &plan)?;
        Ok(EXIT_OK)
    })
}

fn emit_search_results(out: &OutputOptions, plan: &SearchPlan) -> Result<()> {
    if out.json {
        println!("{}", json::from_search(plan).to_line()?);
        return Ok(());
    }
    emit_skipped(out, &plan.skipped)?;

    let mut stdout = io::stdout().lock();

    if !out.quiet {
        for file in &plan.files {
            if out.verbose {
                writeln!(
                    stdout,
                    "--- {} ({} match(es)) ---",
                    file.path.display(),
                    file.matches.len()
                )?;
            }
            for m in &file.matches {
                writeln!(stdout, "{}:{}:{}: {}", file.path.display(), m.line, m.column, m.snippet)?;
            }
        }
        writeln!(stdout)?;
    }

    let nfiles = plan.files.len();
    writeln!(
        stdout,
        "{} {} in {} {}, {} files scanned",
        plan.total_matches,
        if plan.total_matches == 1 { "match" } else { "matches" },
        nfiles,
        if nfiles == 1 { "file" } else { "files" },
        plan.files_scanned,
    )?;
    Ok(())
}

fn dispatch_plan(cli: &Cli, plan: &Plan) -> Result<u8> {
    // Checked before anything is written, against the plan whose
    // post-images are about to be committed - the same read, not a
    // second one.
    if let Some(expected) = cli.guard.expect.as_deref()
        && let Err(err) = verify_digest(expected, plan)
    {
        return handle_plan_error(err, &cli.output);
    }
    emit_skipped(&cli.output, &plan.skipped)?;
    emit_unmatched_names(&cli.output, &plan.unmatched_names);

    if cli.apply {
        emit_apply(&cli.output, plan).context("emit apply output")?;
        let outcome = apply_changes(plan).context("apply changes")?;
        if cli.output.json {
            let given = cli.output.given_diff_bytes();
            let limit = json::apply_diff_limit(given, cli.guard.expect.is_some());
            let report = json::from_apply(plan, &outcome, limit);
            println!("{}", report.to_line()?);
        } else {
            for backup in &outcome.not_removed {
                let path = backup.path.display();
                eprintln!("recast: the backup {path} could not be deleted: {}", backup.detail);
            }
        }
        return Ok(EXIT_OK);
    }

    if cli.check {
        let would_change = plan.changes.len();
        if cli.output.json {
            println!("{}", json::from_check(plan).to_line()?);
        }
        if would_change == 0 {
            return Ok(EXIT_OK);
        }
        return Ok(EXIT_CHECK_WOULD_CHANGE);
    }

    emit_diff(&cli.output, plan).context("emit diff output")?;
    Ok(EXIT_OK)
}

fn run_structural(cli: &Cli, lang: Language, query: &str, template: &str) -> Result<u8> {
    if cli.stdin {
        let mut buf = String::new();
        io::stdin().lock().read_to_string(&mut buf).context("read stdin")?;
        let outcome = match structural_rewrite(lang, &buf, query, template) {
            Ok(o) => o,
            Err(e) => return handle_plan_error(e, &cli.output),
        };
        if let Err(e) = check_match_counts(outcome.matches, cli.min_matches(), cli.guard.at_most) {
            return handle_plan_error(e, &cli.output);
        }
        io::stdout().lock().write_all(outcome.text.as_bytes()).context("write stdout")?;
        return Ok(EXIT_OK);
    }

    let paths = cli.paths_as_pathbufs();
    let opts = cli.plan_options();
    let plan = match plan_structural_rewrite(
        lang,
        query,
        template,
        &paths,
        &opts,
        cli.structural.include_leading_attrs,
    ) {
        Ok(p) => p,
        Err(e) => return handle_plan_error(e, &cli.output),
    };

    dispatch_plan(cli, &plan)
}

fn run_stdin(
    cli: &Cli,
    pattern: &str,
    replacement: &str,
    script: Option<&ScriptRewriter>,
) -> Result<u8> {
    // A script computes the replacement, so the argument is never read.
    let replacement = if script.is_some() { "" } else { replacement };
    let compiled = CompiledPattern::compile(pattern, replacement, &cli.pattern_options())
        .context("compile pattern")?;

    let mut buf = String::new();
    io::stdin().lock().read_to_string(&mut buf).context("read stdin")?;
    let outcome = match script {
        Some(s) => rewrite_text_scripted(&compiled, s, &buf)?,
        None => rewrite_text(&compiled, &buf)?,
    };

    if let Err(e) = check_match_counts(outcome.matches, cli.min_matches(), cli.guard.at_most) {
        let near = || NearPatterns::of_pattern(pattern, &cli.pattern_options()).count_in(&buf);
        return handle_plan_error(e.with_near_misses(near), &cli.output);
    }

    io::stdout().lock().write_all(outcome.after.as_bytes()).context("write stdout")?;
    Ok(EXIT_OK)
}

/// Name the files that were not searched, on stderr. Binary files below a
/// folder are not worth a line of their own: most projects hold some.
fn emit_skipped(out: &OutputOptions, skipped: &SkippedFiles) -> Result<()> {
    if out.json {
        return Ok(());
    }
    let mut stderr = io::stderr().lock();
    let files = skipped.may_hold_matches();
    if !files.is_empty() {
        write!(stderr, "recast: skipped {} file(s) that may hold matches", files.len())?;
        match skipped.count(SkipReason::Binary) {
            0 => writeln!(stderr)?,
            binaries => writeln!(stderr, ", and {binaries} binary file(s)")?,
        }
        list_skipped(out, &mut stderr, files)?;
    }
    let binaries = skipped.named_binaries();
    if !binaries.is_empty() {
        let count = binaries.len();
        writeln!(
            stderr,
            "recast: {count} file(s) named as a path are binary and were not searched"
        )?;
        list_skipped(out, &mut stderr, binaries)?;
    }
    Ok(())
}

fn list_skipped(out: &OutputOptions, to: &mut impl Write, files: &[SkippedFile]) -> Result<()> {
    if out.quiet {
        return Ok(());
    }
    let listed = &files[..files.len().min(SkippedFiles::MAX_LISTED)];
    for file in listed {
        writeln!(to, "  {}: {}", file.path.display(), file.detail)?;
    }
    if files.len() > listed.len() {
        writeln!(to, "  and {} more", files.len() - listed.len())?;
    }
    Ok(())
}

/// Name what a rename did not find, on stderr.
fn emit_unmatched_names(out: &OutputOptions, names: &[String]) {
    if !out.json && !names.is_empty() {
        let listed: Vec<String> = names.iter().map(|name| format!("`{name}`")).collect();
        eprintln!("recast: {} name(s) matched nothing: {}", names.len(), listed.join(", "));
    }
}

/// What a run says that found nothing to change and may.
fn no_change_note(outcome: PlanOutcome) -> Option<&'static str> {
    match outcome {
        PlanOutcome::Changes => None,
        PlanOutcome::AlreadyApplied => Some("recast: already applied; no changes needed."),
        PlanOutcome::NothingSearched => Some("recast: no file was searched, so nothing changes."),
    }
}

fn emit_diff(out: &OutputOptions, plan: &Plan) -> Result<()> {
    if out.json {
        let limit = out.given_diff_bytes().unwrap_or(json::DEFAULT_MAX_DIFF_BYTES);
        println!("{}", json::from_plan(plan, limit).to_line()?);
        return Ok(());
    }

    let mut stdout = io::stdout().lock();
    if let Some(note) = no_change_note(plan.outcome) {
        writeln!(stdout, "{note}")?;
        return Ok(());
    }
    if !out.quiet {
        plan.write_diffs(&mut stdout)?;
    }
    writeln!(
        stdout,
        "recast: {} file(s) would change, {} match(es) across {} scanned.",
        plan.changes.len(),
        plan.total_matches,
        plan.files_scanned
    )?;
    // Full digest, not the short form: this is meant to be pasted into
    // `--apply --expect`, and a prefix is not an approval.
    writeln!(stdout, "recast: plan {}", plan.digest)?;
    writeln!(stdout, "recast: apply exactly this with --expect {}", plan.digest)?;
    Ok(())
}

fn emit_apply(out: &OutputOptions, plan: &Plan) -> Result<()> {
    if out.json {
        return Ok(());
    }
    let mut stderr = io::stderr().lock();
    if let Some(note) = no_change_note(plan.outcome) {
        writeln!(stderr, "{note}")?;
        return Ok(());
    }
    if out.verbose {
        for change in &plan.changes {
            writeln!(
                stderr,
                "recast: writing {} ({} match(es))",
                change.path.display(),
                change.matches
            )?;
        }
    }
    writeln!(
        stderr,
        "recast: applying {} file(s), {} match(es).",
        plan.changes.len(),
        plan.total_matches
    )?;
    Ok(())
}

/// Print an engine error with the flags that could clear it. With `--json`
/// the error goes on to [`failure::report`], which prints every JSON error.
fn handle_plan_error(err: CoreError, out: &OutputOptions) -> Result<u8> {
    if out.json {
        return Err(err.into());
    }
    eprintln!("recast: {err}{}", remedy_hint(&err));
    if let Some(skipped) = err.skipped() {
        emit_skipped(out, skipped)?;
    }
    Ok(failure::exit_code(&err))
}

/// This binary's spelling of a [`Remedy`]. `recast-core` names the knob,
/// not the flag, because the MCP server renders the same knob as
/// `word: true`.
fn remedy_flag(remedy: Remedy) -> &'static str {
    match remedy {
        Remedy::AtLeast => "--at-least",
        Remedy::AtMost => "--at-most",
        Remedy::MaxBytes => "--max-bytes",
        Remedy::MaxFiles => "--max-files",
        Remedy::MaxScan => "--max-scan",
        Remedy::Word => "--word",
        Remedy::WithoutWord => "without --word",
        Remedy::IgnoreCase => "--ignore-case",
        Remedy::Hidden => "--hidden",
        Remedy::NoIgnore => "--no-ignore",
        Remedy::AllowNonConvergent => "--allow-non-convergent",
        Remedy::AllowSyntaxErrors => "--allow-syntax-errors",
        Remedy::SplitHardLinks => "--split-hard-links",
        Remedy::ForceLock => "--force",
        Remedy::Threads => "--threads",
    }
}

/// What an edit in a batch file has in place of a flag.
fn edit_option(remedy: Remedy) -> Option<&'static str> {
    match remedy {
        Remedy::AtLeast => Some("`at_least` in the edit"),
        Remedy::Word => Some("`word` in the edit"),
        Remedy::WithoutWord => Some("the edit without `word`"),
        Remedy::IgnoreCase => Some("`ignore_case` in the edit"),
        Remedy::AllowNonConvergent => Some("`allow_non_convergent` in the edit"),
        _ => None,
    }
}

fn remedy_hint(err: &CoreError) -> String {
    let remedies = err.remedies();
    if remedies.is_empty() {
        return String::new();
    }
    // Of the parts of a batch, only an edit has options, so only its errors
    // offer one of them.
    let is_part = matches!(err, CoreError::InPlace { .. });
    let spell =
        |remedy| edit_option(remedy).filter(|_| is_part).unwrap_or_else(|| remedy_flag(remedy));
    let names: Vec<&str> = remedies.into_iter().map(spell).collect();
    format!("; see {}", names.join(" / "))
}

fn run_batch(cli: &Cli) -> Result<u8> {
    let Some(file) = cli.batch.as_deref() else {
        return Err(missing_argument("--batch requires a file").into());
    };
    let batch = batch_file::load(file)?;

    // Lock over the rules' own scopes, before planning, so the inputs
    // cannot move between the read and the write.
    let scopes: Vec<PathBuf> = batch.rules().iter().flat_map(|r| r.paths.iter().cloned()).collect();
    let _lock = if cli.apply && !cli.force {
        match acquire_workspace_lock_for_paths(&scopes) {
            Ok(lock) => Some(lock),
            Err(err) => return handle_plan_error(err, &cli.output),
        }
    } else {
        None
    };

    let pool = build_pool(cli.threads).context("configure worker thread pool")?;
    pool.install(|| {
        let opts = cli.plan_options();
        let plan = match plan_batch(&batch, &opts) {
            Ok(plan) => plan,
            Err(err) => return handle_plan_error(err, &cli.output),
        };
        dispatch_plan(cli, &plan)
    })
}

/// Refuse unless the tree still produces the plan that was approved.
fn verify_digest(expected: &str, plan: &Plan) -> std::result::Result<(), CoreError> {
    let Some(expected) = PlanDigest::parse_hex(expected) else {
        return Err(CoreError::MalformedPlanDigest { got: expected.to_owned() });
    };
    if expected != plan.digest {
        return Err(CoreError::PlanDigestMismatch {
            expected: expected.to_hex(),
            actual: plan.digest.to_hex(),
        });
    }
    Ok(())
}

fn run_rename(cli: &Cli) -> Result<u8> {
    let map = match RenameMap::new(cli.rename_pairs()?) {
        Ok(map) => map,
        Err(err) => return handle_plan_error(err, &cli.output),
    };
    if !map.rerunnable() && !cli.output.json && !cli.output.quiet {
        eprintln!(
            "recast: this map is correct exactly once: a replacement reuses a name the map \
             also renames, so running it again would keep rewriting."
        );
    }

    if cli.stdin {
        let mut buf = String::new();
        io::stdin().lock().read_to_string(&mut buf).context("read stdin")?;
        let found = NamesFound::default();
        let outcome = map.rewrite_noting(&buf, &found);
        if let Err(err) = check_match_counts(outcome.matches, cli.min_matches(), cli.guard.at_most)
        {
            let near = || NearPatterns::of_rename(&map).count_in(&buf);
            return handle_plan_error(err.with_near_misses(near), &cli.output);
        }
        if outcome.matches > 0 {
            emit_unmatched_names(&cli.output, &map.names_not_in(&found));
        }
        io::stdout().lock().write_all(outcome.after.as_bytes()).context("write stdout")?;
        return Ok(EXIT_OK);
    }

    let pool = build_pool(cli.threads).context("configure worker thread pool")?;
    pool.install(|| {
        let paths = cli.positional_paths();
        let opts = cli.plan_options();
        let plan = match plan_rename(&map, &paths, &opts) {
            Ok(plan) => plan,
            Err(err) => return handle_plan_error(err, &cli.output),
        };
        dispatch_plan(cli, &plan)
    })
}

fn acquire_workspace_lock_for(cli: &Cli) -> std::result::Result<Option<WorkspaceLock>, CoreError> {
    // Batch mode locks itself: its scopes live in the batch file, which
    // has not been read yet here, and the positional paths it would
    // otherwise use default to the current directory - locking the
    // wrong tree entirely.
    if !cli.apply || cli.force || cli.stdin || cli.batch.is_some() {
        return Ok(None);
    }
    let raw_paths: Vec<PathBuf> =
        if cli.rename.is_empty() { cli.paths_as_pathbufs() } else { cli.positional_paths() };
    acquire_workspace_lock_for_paths(&raw_paths).map(Some)
}

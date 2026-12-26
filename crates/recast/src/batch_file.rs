//! Read the JSON file that `--batch` names.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use anyhow::Result;
use recast_core::json::ErrorType;
use recast_core::{Batch, BatchRule, RenameMap, RuleChange, TextEdit};

use crate::failure::CliError;

#[derive(Debug, serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct BatchFile {
    /// Each is a [`BatchFileRule`], read on its own so that an error can say
    /// which one it is about.
    rewrites: Vec<serde_json::Value>,
}

/// It has either `rename` or `edits`.
#[derive(Debug, serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct BatchFileRule {
    paths: Vec<PathBuf>,
    /// Old name -> new name, as `--rename` takes, but scoped to `paths`.
    rename: Option<BTreeMap<String, String>>,
    edits: Option<Vec<TextEdit>>,
}

pub(crate) fn load(path: &Path) -> Result<Batch> {
    let text = std::fs::read_to_string(path).map_err(|err| {
        CliError::new(ErrorType::Io, format!("read batch file {}", path.display())).caused_by(err)
    })?;
    let parsed: BatchFile = serde_json::from_str(&text).map_err(|err| {
        CliError::new(ErrorType::InvalidBatch, format!("parse batch file {}", path.display()))
            .caused_by(err)
    })?;

    let mut rules = Vec::with_capacity(parsed.rewrites.len());
    for (index, rule) in parsed.rewrites.into_iter().enumerate() {
        let error = |error_type, message: String| {
            let place = format!("rule {} of {}", index + 1, path.display());
            CliError::new(error_type, format!("{place}: {message}"))
        };
        let rule: BatchFileRule = serde_json::from_value(rule)
            .map_err(|err| error(ErrorType::InvalidBatch, err.to_string()))?;
        let change = match (rule.rename, rule.edits) {
            (Some(names), None) => {
                let map = RenameMap::new(names.into_iter().collect())
                    .map_err(|err| error(err.error_type(), err.to_string()))?;
                RuleChange::Rename(map)
            }
            (None, Some(edits)) => RuleChange::Edits(edits),
            (Some(_), Some(_)) | (None, None) => {
                let message = "it needs either `rename` or `edits`".to_owned();
                return Err(error(ErrorType::InvalidBatch, message).into());
            }
        };
        rules.push(BatchRule { paths: rule.paths, change });
    }
    Batch::new(rules).map_err(anyhow::Error::from)
}

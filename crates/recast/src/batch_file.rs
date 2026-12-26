//! Read the JSON file that `--batch` names.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use anyhow::Result;
use recast_core::json::ErrorKind;
use recast_core::{Batch, BatchRule, RenameMap};

use crate::failure::CliError;

#[derive(Debug, serde::Deserialize)]
struct BatchFile {
    rewrites: Vec<BatchFileRule>,
}

#[derive(Debug, serde::Deserialize)]
struct BatchFileRule {
    paths: Vec<PathBuf>,
    /// Old name -> new name, as `--rename` takes, but scoped to `paths`.
    rename: BTreeMap<String, String>,
}

pub(crate) fn load(path: &Path) -> Result<Batch> {
    let text = std::fs::read_to_string(path).map_err(|err| {
        CliError::new(ErrorKind::Io, format!("read batch file {}", path.display())).caused_by(err)
    })?;
    let parsed: BatchFile = serde_json::from_str(&text).map_err(|err| {
        CliError::new(ErrorKind::InvalidBatch, format!("parse batch file {}", path.display()))
            .caused_by(err)
    })?;

    let mut rules = Vec::with_capacity(parsed.rewrites.len());
    for (index, rule) in parsed.rewrites.into_iter().enumerate() {
        let pairs: Vec<(String, String)> = rule.rename.into_iter().collect();
        let map = RenameMap::new(pairs).map_err(|err| {
            CliError::new(err.kind(), format!("rule {} of {}: {err}", index + 1, path.display()))
        })?;
        rules.push(BatchRule { paths: rule.paths, map });
    }
    Batch::new(rules).map_err(anyhow::Error::from)
}

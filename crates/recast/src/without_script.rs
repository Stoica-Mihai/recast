//! What stands in for the engine's script mode in a build without the
//! `script` feature. `--script` is still an argument there, and says what is
//! missing. No script can be made, so nothing after that is ever run.

use std::path::Path;

use recast_core::json::ErrorKind;
use recast_core::{CompiledPattern, Plan, PlanOptions, Result, RewriteOutcome};

use crate::failure::CliError;

pub(crate) enum ScriptRewriter {}

impl ScriptRewriter {
    pub(crate) fn from_file(_: &Path) -> std::result::Result<Self, CliError> {
        let message = "--script needs the cargo feature `script`, which this build of recast \
                       does not have";
        Err(CliError::new(ErrorKind::InvalidArguments, message))
    }
}

pub(crate) fn plan_rewrite_scripted<P>(
    _: &str,
    script: &ScriptRewriter,
    _: &[P],
    _: &PlanOptions,
) -> Result<Plan> {
    match *script {}
}

pub(crate) fn rewrite_text_scripted(
    _: &CompiledPattern,
    script: &ScriptRewriter,
    _: &str,
) -> Result<RewriteOutcome> {
    match *script {}
}

//! How an error leaves the program: as one JSON line on stdout with
//! `--json`, as text on stderr without it.

use std::error::Error as StdError;
use std::fmt;
use std::io::{self, Write};

use recast_core::Error as CoreError;
use recast_core::json::{self, ErrorKind, JsonReport};

use crate::{EXIT_GUARD_VIOLATED, EXIT_INTERNAL};

/// The argument parser's own exit code. `EXIT_GUARD_VIOLATED` has the same
/// value, so a script tells them apart by the `error` field.
const EXIT_USAGE: u8 = 2;

/// An error of this program rather than the engine's, with the type that
/// `--json` reports for it.
#[derive(Debug)]
pub(crate) struct CliError {
    error_type: ErrorKind,
    message: String,
    source: Option<Box<dyn StdError + Send + Sync>>,
}

impl CliError {
    pub(crate) fn new(error_type: ErrorKind, message: impl Into<String>) -> Self {
        Self { error_type, message: message.into(), source: None }
    }

    pub(crate) fn caused_by(self, source: impl StdError + Send + Sync + 'static) -> Self {
        Self { source: Some(Box::new(source)), ..self }
    }
}

impl fmt::Display for CliError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.message)
    }
}

impl StdError for CliError {
    fn source(&self) -> Option<&(dyn StdError + 'static)> {
        self.source.as_deref().map(|source| source as _)
    }
}

/// The exit code for an error of the engine.
pub(crate) fn exit_code(err: &CoreError) -> u8 {
    match err {
        CoreError::TooFewMatches { .. } | CoreError::TooManyMatches { .. } => EXIT_GUARD_VIOLATED,
        _ => EXIT_INTERNAL,
    }
}

/// Print `err` and return the exit code. Every error that ends a run
/// passes here, so none can leave a `--json` caller without a report.
pub(crate) fn report(err: &anyhow::Error, as_json: bool) -> u8 {
    let code = err.downcast_ref::<CoreError>().map_or(EXIT_INTERNAL, exit_code);
    // If stdout takes no report, stderr gets the error as text.
    if as_json && print_line(&json_report(err, code)).is_ok() {
        return code;
    }
    eprintln!("recast: {err}");
    for cause in err.chain().skip(1) {
        eprintln!("  caused by: {cause}");
    }
    code
}

fn json_report(err: &anyhow::Error, code: u8) -> JsonReport<'_> {
    if let Some(engine) = err.downcast_ref::<CoreError>() {
        return json::from_error(engine, code);
    }
    // What is neither the engine's nor a `CliError` is a failure to read
    // stdin or to write stdout.
    let error_type =
        err.downcast_ref::<CliError>().map_or(ErrorKind::Io, |failure| failure.error_type);
    own_report(error_type, format!("{err:#}"), code)
}

fn own_report(error: ErrorKind, message: String, exit_code: u8) -> JsonReport<'static> {
    JsonReport::Error {
        error,
        message,
        exit_code,
        remedies: Vec::new(),
        near_misses: None,
        skipped: None,
        not_restored: &[],
        not_removed: &[],
    }
}

fn print_line(report: &JsonReport<'_>) -> anyhow::Result<()> {
    let line = report.to_line()?;
    writeln!(io::stdout().lock(), "{line}")?;
    Ok(())
}

/// Print an error of the argument parser and return the exit code. `--help`
/// and `--version` arrive here too, and stay text.
///
/// Nothing was parsed, so `--json` is looked for in `args` directly.
pub(crate) fn report_usage(
    err: &clap::Error,
    args: impl Iterator<Item = std::ffi::OsString>,
) -> u8 {
    let as_json = args.take_while(|arg| arg != "--").any(|arg| arg == "--json");
    if !as_json || !err.use_stderr() {
        err.exit();
    }
    let text = err.to_string();
    let end = ["\n\nUsage:", "\n\nFor more information"]
        .iter()
        .filter_map(|mark| text.find(mark))
        .min()
        .unwrap_or(text.len());
    let message = text[..end].trim_start_matches("error: ").to_owned();
    if print_line(&own_report(ErrorKind::InvalidArguments, message, EXIT_USAGE)).is_err() {
        err.exit();
    }
    EXIT_USAGE
}

//! What stands in for the engine's structural mode in a build without any
//! `lang-*` feature. `--lang` is still an argument there, and says what is
//! missing. There is no language, so nothing after that is ever run.

use recast_core::json::ErrorKind;
use recast_core::{Plan, PlanOptions, Result, SearchOptions, SearchPlan};

use crate::failure::CliError;

#[derive(Clone, Copy)]
pub(crate) enum Language {}

pub(crate) struct StructuralOutcome {
    pub(crate) text: String,
    pub(crate) matches: usize,
}

impl Language {
    pub(crate) fn from_name(name: &str) -> std::result::Result<Self, CliError> {
        let message = format!(
            "unknown language `{name}`: this build of recast has none, because it was made \
             without a cargo feature such as `lang-rust`"
        );
        Err(CliError::new(ErrorKind::UnknownLanguage, message))
    }
}

pub(crate) fn compile_friendly_query(lang: Language, _: &str) -> Result<String> {
    match lang {}
}

pub(crate) fn plan_structural_rewrite<P>(
    lang: Language,
    _: &str,
    _: &str,
    _: &[P],
    _: &PlanOptions,
    _: bool,
) -> Result<Plan> {
    match lang {}
}

pub(crate) fn plan_structural_search<P>(
    lang: Language,
    _: &str,
    _: &[P],
    _: &SearchOptions,
) -> Result<SearchPlan> {
    match lang {}
}

pub(crate) fn structural_rewrite(
    lang: Language,
    _: &str,
    _: &str,
    _: &str,
) -> Result<StructuralOutcome> {
    match lang {}
}

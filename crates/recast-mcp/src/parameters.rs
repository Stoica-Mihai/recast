//! Read the arguments of a call, and refuse the ones that its tool does not
//! have.

use std::borrow::Cow;
use std::fmt::Display;

use rmcp::ErrorData as McpError;
use rmcp::handler::server::common::FromContextPart;
use rmcp::handler::server::tool::{ToolCallContext, schema_for_type};
use rmcp::schemars::{JsonSchema, Schema, SchemaGenerator};
use serde::de::DeserializeOwned;
use serde_json::Value;

use crate::server::invalid_args;

/// The arguments of a call. The type of this name in rmcp 3.17.0 ignores an
/// argument it does not know. The `tool` macro finds the schema by the name.
pub struct Parameters<T>(pub T);

impl<T: JsonSchema> JsonSchema for Parameters<T> {
    fn schema_name() -> Cow<'static, str> {
        T::schema_name()
    }

    fn json_schema(generator: &mut SchemaGenerator) -> Schema {
        T::json_schema(generator)
    }
}

impl<S, T> FromContextPart<ToolCallContext<'_, S>> for Parameters<T>
where
    T: DeserializeOwned + JsonSchema + 'static,
{
    fn from_context_part(context: &mut ToolCallContext<'_, S>) -> Result<Self, McpError> {
        let arguments = context.arguments.take().unwrap_or_default();
        // serde cannot refuse unknown fields in a struct with flattened parts.
        let schema = schema_for_type::<T>();
        let known: Vec<&String> = schema
            .get("properties")
            .and_then(Value::as_object)
            .into_iter()
            .flatten()
            .map(|(name, _)| name)
            .collect();
        let unknown: Vec<&String> = arguments.keys().filter(|name| !known.contains(name)).collect();
        if !unknown.is_empty() {
            return Err(invalid_args(&format!(
                "{} has no argument {}. It has {}",
                context.name,
                quoted(&unknown),
                quoted(&known)
            )));
        }
        serde_json::from_value(Value::Object(arguments))
            .map(Self)
            .map_err(|error| invalid_args(&error.to_string()))
    }
}

pub(crate) fn quoted(names: &[impl Display]) -> String {
    names.iter().map(|name| format!("`{name}`")).collect::<Vec<_>>().join(", ")
}

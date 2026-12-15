//! JSON Schema representations of Jiff 1.x temporal wire values.
//!
//! Schemars currently implements `JsonSchema` for Jiff 0.2 only. The API
//! serializes Jiff 1.x dates and timestamps in the same string formats.

use schemars::{Schema, SchemaGenerator, json_schema};

pub(crate) fn date(_: &mut SchemaGenerator) -> Schema {
    json_schema!({"type": "string", "format": "date"})
}

pub(crate) fn timestamp(_: &mut SchemaGenerator) -> Schema {
    json_schema!({"type": "string", "format": "date-time"})
}

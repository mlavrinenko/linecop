//! `restrictions`: named partial cap sets a rule applies.

use anyhow::{Result, bail};
use schemars::{Schema, SchemaGenerator};

use super::{CapSet, CapValue, Config, Select};

/// A named restriction: a cap set the resolver overlays field by field.
pub type Restriction = CapSet;

/// The JSON Schema for `restrictions`: a scalar or a map, never `false`.
pub(super) fn schema(generator: &mut SchemaGenerator) -> Schema {
    let value = generator.subschema_for::<CapValue>();
    serde_json::json!({
        "description": "A named partial cap set a rule may apply; a restriction is never `false` itself.",
        "oneOf": [
            {
                "description": "A line count for the `file` measure.",
                "type": "integer",
                "format": "uint64",
                "minimum": 0
            },
            {
                "description": "A map of measure names to caps; `false` disables one measure.",
                "type": "object",
                "additionalProperties": value.as_value().clone(),
                "minProperties": 1
            }
        ]
    })
    .try_into()
    .expect("valid restriction schema")
}

/// Validates one cap set.
///
/// # Errors
/// Fails on an unknown scope, a cap with no count, or `bytes` on a per-file measure.
pub(super) fn validate_cap_set(config: &Config, caps: &CapSet, location: &str) -> Result<()> {
    for (name, value) in caps {
        let scope = config.scope(name);
        if name != "file" && scope.is_none() {
            bail!("{location}: unknown scope {name:?}");
        }
        let CapValue::Limited(cap) = value else {
            continue;
        };
        if let Some(message) = &cap.message {
            super::validate_message(message, &format!("{location}.{name}"))?;
        }
        if cap.is_empty() {
            if cap.message.is_some() {
                bail!("{location}.{name} sets only `message`; a cap needs `lines` or `bytes`");
            }
            bail!("{location}.{name} sets neither `lines` nor `bytes`");
        }
        if cap.bytes.is_some() && scope.is_some_and(|scope| scope.select == Select::CommentLines) {
            bail!(
                "{location}.{name} measures comment lines per file and takes \
                 lines only, so `bytes` is not supported"
            );
        }
    }
    Ok(())
}

/// Validates every named restriction.
///
/// # Errors
/// Fails on an empty or reserved name, an empty restriction, or a rejected cap set.
pub(super) fn validate_restrictions(config: &Config) -> Result<()> {
    for (name, caps) in &config.restrictions {
        if name.trim().is_empty() {
            bail!("restriction name is empty");
        }
        if name == "ignore" {
            bail!("`ignore` is a rule action, not a restriction name");
        }
        if caps.is_empty() {
            bail!("restriction {name:?} sets no cap; a restriction is a cap set, never `false`");
        }
        validate_cap_set(config, caps, &format!("restriction {name:?}"))?;
    }
    Ok(())
}

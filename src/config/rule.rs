//! `rules`: ordered selectors with the restrictions they apply.

use std::borrow::Cow;
use std::collections::BTreeSet;
use std::fmt;

use anyhow::{Result, bail};

use super::Config;
use schemars::{JsonSchema, Schema, SchemaGenerator};
use serde::de::{self, SeqAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize, Serializer};

/// One ordered rule: when `where` holds, `apply` overlays its restrictions.
#[derive(Debug, Clone, Deserialize, Serialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Rule {
    /// A boolean expression over group names and `languages.<name>`, using
    /// `&&`, `||`, `!` and parentheses.
    #[serde(rename = "where")]
    pub r#where: String,
    /// A restriction name, an array of distinct restriction names, or `ignore`
    /// to stop checking the file.
    pub apply: Apply,
}

/// What a matching rule does.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Apply {
    /// Stop checking the file.
    Ignore,
    /// Overlay one restriction.
    Restriction(String),
    /// Overlay several restrictions in order.
    Restrictions(Vec<String>),
}

impl<'de> Deserialize<'de> for Apply {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        deserializer.deserialize_any(ApplyVisitor)
    }
}

struct ApplyVisitor;

impl<'de> Visitor<'de> for ApplyVisitor {
    type Value = Apply;

    fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("a restriction name, an array of names, or `ignore`")
    }

    fn visit_str<E>(self, value: &str) -> Result<Self::Value, E>
    where
        E: de::Error,
    {
        if value == "ignore" {
            Ok(Apply::Ignore)
        } else {
            Ok(Apply::Restriction(value.to_owned()))
        }
    }

    fn visit_seq<A>(self, mut seq: A) -> Result<Self::Value, A::Error>
    where
        A: SeqAccess<'de>,
    {
        let mut names = Vec::new();
        while let Some(name) = seq.next_element::<String>()? {
            names.push(name);
        }
        Ok(Apply::Restrictions(names))
    }
}

impl Serialize for Apply {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        match self {
            Self::Ignore => serializer.serialize_str("ignore"),
            Self::Restriction(name) => serializer.serialize_str(name),
            Self::Restrictions(names) => names.serialize(serializer),
        }
    }
}

impl JsonSchema for Apply {
    fn schema_name() -> Cow<'static, str> {
        "Apply".into()
    }

    fn inline_schema() -> bool {
        true
    }

    fn json_schema(_generator: &mut SchemaGenerator) -> Schema {
        serde_json::json!({
            "description": "A restriction name, an array of restriction names, or `ignore`.",
            "oneOf": [
                {
                    "description": "A restriction name, or `ignore` to stop checking the file.",
                    "type": "string"
                },
                {
                    "description": "Restriction names overlaid in order.",
                    "type": "array",
                    "items": {
                        "type": "string"
                    },
                    "minItems": 1
                }
            ]
        })
        .try_into()
        .expect("valid apply schema")
    }
}

/// Validates every rule's shape and names.
///
/// # Errors
/// Fails on an empty `where`, a malformed `apply`, or an unknown restriction.
pub(super) fn validate(config: &Config) -> Result<()> {
    for (idx, rule) in config.rules.iter().enumerate() {
        let location = format!("rule #{}", idx + 1);
        if rule.r#where.trim().is_empty() {
            bail!("{location}: `where` is empty");
        }
        match &rule.apply {
            Apply::Ignore => {}
            Apply::Restriction(name) => {
                if name.trim().is_empty() {
                    bail!("{location}: `apply` names an empty restriction");
                }
                if name == "ignore" {
                    bail!("{location}: `ignore` is a rule action, not a restriction name");
                }
                check_known(config, &location, name)?;
            }
            Apply::Restrictions(names) => {
                if names.is_empty() {
                    bail!("{location}: `apply` is an empty array");
                }
                let mut seen = BTreeSet::new();
                for name in names {
                    if name == "ignore" {
                        bail!("{location}: `ignore` is a rule action, not an array entry");
                    }
                    if name.trim().is_empty() {
                        bail!("{location}: `apply` names an empty restriction");
                    }
                    if !seen.insert(name) {
                        bail!("{location}: `apply` names {name:?} twice");
                    }
                }
                for name in names {
                    check_known(config, &location, name)?;
                }
            }
        }
    }
    Ok(())
}

fn check_known(config: &Config, location: &str, name: &str) -> Result<()> {
    if !config.restrictions.contains_key(name) {
        bail!("{location}: unknown restriction {name:?}");
    }
    Ok(())
}

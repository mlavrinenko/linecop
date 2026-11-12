use std::borrow::Cow;

use schemars::{JsonSchema, Schema, SchemaGenerator};
use serde::{Deserialize, Deserializer, Serialize, Serializer};

use super::Config;

/// What a scope selects.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Deserialize, Serialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub enum Select {
    /// Comment nodes.
    #[default]
    Comment,
}

/// What a scope measures.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub enum Per {
    /// Each block separately.
    Block,
    /// The whole file.
    File,
}

/// How many blank lines may sit between two comment nodes that still form one
/// block.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Gap {
    /// No upper bound.
    Any,
    /// At most this many blank lines.
    Max(u64),
}

#[derive(Deserialize)]
#[serde(untagged)]
enum GapRepr {
    Word(GapWord),
    Max(u64),
}

#[derive(Deserialize)]
#[serde(rename_all = "kebab-case")]
enum GapWord {
    Any,
}

impl<'de> Deserialize<'de> for Gap {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        match GapRepr::deserialize(deserializer)? {
            GapRepr::Word(GapWord::Any) => Ok(Self::Any),
            GapRepr::Max(max) => Ok(Self::Max(max)),
        }
    }
}

impl Serialize for Gap {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        match *self {
            Self::Any => serializer.serialize_str("any"),
            Self::Max(max) => serializer.serialize_u64(max),
        }
    }
}

impl JsonSchema for Gap {
    fn schema_name() -> Cow<'static, str> {
        "Gap".into()
    }

    fn inline_schema() -> bool {
        true
    }

    fn json_schema(_generator: &mut SchemaGenerator) -> Schema {
        serde_json::json!({
            "oneOf": [
                {
                    "type": "string",
                    "const": "any"
                },
                {
                    "type": "integer",
                    "format": "uint64",
                    "minimum": 0
                }
            ]
        })
        .try_into()
        .expect("valid gap schema")
    }
}

/// A `scopes` entry: an unset key keeps the built-in scope's value.
#[derive(Debug, Clone, Default, Deserialize, Serialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Scope {
    /// What to select; only `comment` is built in.
    #[serde(default)]
    pub select: Option<Select>,
    /// Whether the cap measures each block or the whole file.
    #[serde(default)]
    pub per: Option<Per>,
    /// Blank lines allowed between merged comment nodes. Block scopes only.
    #[serde(default)]
    pub gap: Option<Gap>,
    /// Message reported when the scope breaches.
    #[serde(default)]
    pub message: Option<String>,
}

/// A scope with every key filled in, built-in values included.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ResolvedScope {
    /// What the scope selects.
    pub select: Select,
    /// Whether it measures each block or the whole file.
    pub per: Per,
    /// Blank lines allowed between merged comment nodes, if it measures blocks.
    pub gap: Option<Gap>,
    /// Message reported when the scope breaches.
    pub message: String,
}

impl ResolvedScope {
    /// The built-in definition of `name`, or `None` when no such scope exists.
    #[must_use]
    pub fn builtin(name: &str) -> Option<Self> {
        match name {
            "comment" => Some(Self {
                select: Select::Comment,
                per: Per::Block,
                gap: Some(Gap::Any),
                message: default_message(Per::Block).to_owned(),
            }),
            "comments" => Some(Self {
                select: Select::Comment,
                per: Per::File,
                gap: None,
                message: default_message(Per::File).to_owned(),
            }),
            _ => None,
        }
    }

    /// This definition with `overrides` applied. A per-file scope carries no
    /// gap, even when it inherits one from a block-shaped built-in; a block
    /// scope with no gap defaults to `any`. The default message follows the
    /// effective `per`, so a block scope moved to the whole file speaks of
    /// comment lines rather than blocks.
    #[must_use]
    pub(crate) fn customized(self, over: Option<&Scope>) -> Self {
        let per = over.and_then(|scope| scope.per).unwrap_or(self.per);
        let gap = match per {
            Per::File => None,
            Per::Block => Some(
                over.and_then(|scope| scope.gap)
                    .or(self.gap)
                    .unwrap_or(Gap::Any),
            ),
        };
        let message = match over.and_then(|scope| scope.message.clone()) {
            Some(message) => message,
            None if per == self.per => self.message,
            None => default_message(per).to_owned(),
        };
        Self {
            select: over.and_then(|scope| scope.select).unwrap_or(self.select),
            per,
            gap,
            message,
        }
    }
}

/// The message a scope reports when the config sets none.
fn default_message(per: Per) -> &'static str {
    match per {
        Per::Block => "comment block is too long",
        Per::File => "too many comment lines",
    }
}

impl Config {
    /// The effective definition of `name`: a built-in scope, customized by
    /// `scopes` when it names one. `None` for a scope that does not exist.
    #[must_use]
    pub fn scope(&self, name: &str) -> Option<ResolvedScope> {
        ResolvedScope::builtin(name).map(|base| base.customized(self.scopes.get(name)))
    }
}

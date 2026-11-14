use std::borrow::Cow;

use schemars::{JsonSchema, Schema, SchemaGenerator};
use serde::{Deserialize, Deserializer, Serialize, Serializer};

use super::Config;

/// What a scope selects.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub enum Select {
    /// Each comment block separately.
    CommentBlock,
    /// Comment lines in the whole file.
    CommentLines,
}

impl Select {
    /// The kebab-case name written in YAML.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::CommentBlock => "comment-block",
            Self::CommentLines => "comment-lines",
        }
    }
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
            "description": "`any`, or the number of blank lines allowed inside a comment block.",
            "oneOf": [
                {
                    "description": "No upper bound.",
                    "type": "string",
                    "const": "any"
                },
                {
                    "description": "At most this many blank lines.",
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

/// A measure definition. `comment-block` and `comment-lines` are built in and
/// tuning them overrides their values; any other name is a custom measure.
#[derive(Debug, Clone, Default, Deserialize, Serialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Scope {
    /// What to select: `comment-block` reports one gauge per block, and
    /// `comment-lines` one per file. Required for a custom scope.
    #[serde(default)]
    pub select: Option<Select>,
    /// Count only comment nodes whose text contains this literal, case-sensitive
    /// substring.
    #[serde(default)]
    pub contains: Option<String>,
    /// Blank lines allowed between merged comment nodes: `any` (default) or a
    /// count. `comment-block` only.
    #[serde(default)]
    pub gap: Option<Gap>,
    /// Message reported when the scope breaches; required for a custom scope.
    /// A cap's own `message` wins over it.
    #[serde(default)]
    pub message: Option<String>,
}

/// A scope with every key filled in, built-in values included.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ResolvedScope {
    /// What the scope selects.
    pub select: Select,
    /// A literal substring a comment node must contain to count, if any.
    pub contains: Option<String>,
    /// Blank lines allowed between merged comment nodes, for block scopes.
    pub gap: Option<Gap>,
    /// Message reported when the scope breaches.
    pub message: String,
}

impl ResolvedScope {
    /// The built-in definition of `name`, or `None` when no such scope exists.
    #[must_use]
    pub fn builtin(name: &str) -> Option<Self> {
        match name {
            "comment-block" => Some(Self {
                select: Select::CommentBlock,
                contains: None,
                gap: Some(Gap::Any),
                message: default_message(Select::CommentBlock).to_owned(),
            }),
            "comment-lines" => Some(Self {
                select: Select::CommentLines,
                contains: None,
                gap: None,
                message: default_message(Select::CommentLines).to_owned(),
            }),
            _ => None,
        }
    }

    /// A custom scope from its definition; `None` without a `select`.
    #[must_use]
    pub fn custom(over: &Scope) -> Option<Self> {
        let select = over.select?;
        let gap = block_gap(select, over.gap, None);
        let message = over
            .message
            .clone()
            .unwrap_or_else(|| default_message(select).to_owned());
        Some(Self {
            select,
            contains: over.contains.clone(),
            gap,
            message,
        })
    }

    /// This definition with `overrides` applied.
    #[must_use]
    pub(crate) fn customized(self, over: Option<&Scope>) -> Self {
        let select = over.and_then(|scope| scope.select).unwrap_or(self.select);
        let contains = over
            .and_then(|scope| scope.contains.clone())
            .or(self.contains);
        let gap = block_gap(select, over.and_then(|scope| scope.gap), self.gap);
        let message = over
            .and_then(|scope| scope.message.clone())
            .unwrap_or(self.message);
        Self {
            select,
            contains,
            gap,
            message,
        }
    }
}

/// The gap for `select`: a per-file scope never carries one.
fn block_gap(select: Select, over: Option<Gap>, base: Option<Gap>) -> Option<Gap> {
    match select {
        Select::CommentBlock => Some(over.or(base).unwrap_or(Gap::Any)),
        Select::CommentLines => None,
    }
}

/// The message a scope reports when the config sets none.
fn default_message(select: Select) -> &'static str {
    match select {
        Select::CommentBlock => "comment block is too long",
        Select::CommentLines => "too many comment lines",
    }
}

impl Config {
    /// The effective definition of `name`: a built-in scope, or a custom one
    /// from `scopes`, with the entry's overrides applied.
    #[must_use]
    pub fn scope(&self, name: &str) -> Option<ResolvedScope> {
        let over = self.scopes.get(name);
        if let Some(base) = ResolvedScope::builtin(name) {
            return Some(base.customized(over));
        }
        over.and_then(ResolvedScope::custom)
    }
}

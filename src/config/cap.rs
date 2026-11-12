use std::borrow::Cow;
use std::fmt;

use schemars::{JsonSchema, Schema, SchemaGenerator};
use serde::de::{self, MapAccess, Visitor};
use serde::ser::SerializeMap as _;
use serde::{Deserialize, Deserializer, Serialize, Serializer};

/// The cap on one scope: a line count, a byte count, or both.
///
/// A scalar in YAML is the line count; `{ lines, bytes }` spells both.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Cap {
    /// The line cap, if any.
    pub lines: Option<u64>,
    /// The byte cap, if any.
    pub bytes: Option<u64>,
}

#[derive(Deserialize)]
#[serde(untagged)]
enum CapRepr {
    Lines(u64),
    Fields(CapFields),
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct CapFields {
    #[serde(default)]
    lines: Option<u64>,
    #[serde(default)]
    bytes: Option<u64>,
}

impl Cap {
    /// A line-only cap.
    #[must_use]
    pub const fn lines(lines: u64) -> Self {
        Self {
            lines: Some(lines),
            bytes: None,
        }
    }

    /// A byte-only cap.
    #[must_use]
    pub const fn bytes(bytes: u64) -> Self {
        Self {
            lines: None,
            bytes: Some(bytes),
        }
    }

    /// A cap from its optional fields, as `{ lines, bytes }` spells it.
    #[must_use]
    pub const fn new(lines: Option<u64>, bytes: Option<u64>) -> Self {
        Self { lines, bytes }
    }

    /// Whether the cap sets neither field.
    #[must_use]
    pub const fn is_empty(self) -> bool {
        self.lines.is_none() && self.bytes.is_none()
    }

    /// This cap over `base`: a field set here wins, an unset one keeps `base`.
    #[must_use]
    pub const fn overlay(self, base: Self) -> Self {
        Self {
            lines: match self.lines {
                Some(lines) => Some(lines),
                None => base.lines,
            },
            bytes: match self.bytes {
                Some(bytes) => Some(bytes),
                None => base.bytes,
            },
        }
    }
}

impl<'de> Deserialize<'de> for Cap {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        match CapRepr::deserialize(deserializer)? {
            CapRepr::Lines(lines) => Ok(Self::lines(lines)),
            CapRepr::Fields(fields) => Ok(Self::new(fields.lines, fields.bytes)),
        }
    }
}

impl Serialize for Cap {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        let mut map = serializer.serialize_map(None)?;
        if let Some(lines) = self.lines {
            map.serialize_entry("lines", &lines)?;
        }
        if let Some(bytes) = self.bytes {
            map.serialize_entry("bytes", &bytes)?;
        }
        map.end()
    }
}

impl JsonSchema for Cap {
    fn schema_name() -> Cow<'static, str> {
        "Cap".into()
    }

    fn inline_schema() -> bool {
        true
    }

    fn json_schema(_generator: &mut SchemaGenerator) -> Schema {
        serde_json::json!({
            "oneOf": [
                {
                    "type": "integer",
                    "format": "uint64",
                    "minimum": 0
                },
                {
                    "type": "object",
                    "properties": {
                        "lines": {
                            "type": "integer",
                            "format": "uint64",
                            "minimum": 0
                        },
                        "bytes": {
                            "type": "integer",
                            "format": "uint64",
                            "minimum": 0
                        }
                    },
                    "additionalProperties": false,
                    "minProperties": 1
                }
            ]
        })
        .try_into()
        .expect("valid cap schema")
    }
}

/// The caps for one `limits` entry, keyed by scope.
///
/// A scalar is the `file` line cap; a map names each scope.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct ScopeCaps {
    /// Cap on the whole file.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub file: Option<Cap>,
    /// Cap on one comment block.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub comment: Option<Cap>,
    /// Cap on comment lines in the whole file.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub comments: Option<Cap>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ScopeCapsFields {
    #[serde(default)]
    file: Option<Cap>,
    #[serde(default)]
    comment: Option<Cap>,
    #[serde(default)]
    comments: Option<Cap>,
}

impl ScopeCaps {
    /// Whether the entry names no scope at all.
    #[must_use]
    pub const fn is_empty(&self) -> bool {
        self.file.is_none() && self.comment.is_none() && self.comments.is_none()
    }
}

/// Reads a `limits` entry as a scalar or a scope map, keeping the map's own
/// unknown-field error instead of an untagged enum's generic one.
struct ScopeCapsVisitor;

impl<'de> Visitor<'de> for ScopeCapsVisitor {
    type Value = ScopeCaps;

    fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("a line count or a map of `file`, `comment` and `comments` caps")
    }

    fn visit_u64<E>(self, lines: u64) -> Result<Self::Value, E>
    where
        E: de::Error,
    {
        Ok(ScopeCaps {
            file: Some(Cap::lines(lines)),
            comment: None,
            comments: None,
        })
    }

    fn visit_i64<E>(self, lines: i64) -> Result<Self::Value, E>
    where
        E: de::Error,
    {
        let lines =
            u64::try_from(lines).map_err(|_| E::custom("a line count must be non-negative"))?;
        self.visit_u64(lines)
    }

    fn visit_map<A>(self, map: A) -> Result<Self::Value, A::Error>
    where
        A: MapAccess<'de>,
    {
        let fields = ScopeCapsFields::deserialize(de::value::MapAccessDeserializer::new(map))?;
        Ok(ScopeCaps {
            file: fields.file,
            comment: fields.comment,
            comments: fields.comments,
        })
    }
}

impl<'de> Deserialize<'de> for ScopeCaps {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        deserializer.deserialize_any(ScopeCapsVisitor)
    }
}

impl JsonSchema for ScopeCaps {
    fn schema_name() -> Cow<'static, str> {
        "ScopeCaps".into()
    }

    fn inline_schema() -> bool {
        true
    }

    fn json_schema(generator: &mut SchemaGenerator) -> Schema {
        let cap = generator.subschema_for::<Cap>();
        serde_json::json!({
            "oneOf": [
                {
                    "type": "integer",
                    "format": "uint64",
                    "minimum": 0
                },
                {
                    "type": "object",
                    "properties": {
                        "file": cap.clone(),
                        "comment": cap.clone(),
                        "comments": cap
                    },
                    "additionalProperties": false,
                    "minProperties": 1
                }
            ]
        })
        .try_into()
        .expect("valid scope caps schema")
    }
}

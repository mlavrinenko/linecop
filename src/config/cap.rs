use std::borrow::Cow;
use std::collections::BTreeMap;
use std::fmt;
use std::iter::FromIterator;

use schemars::{JsonSchema, Schema, SchemaGenerator};
use serde::de::{self, MapAccess, Visitor};
use serde::ser::SerializeMap as _;
use serde::{Deserialize, Deserializer, Serialize, Serializer};

/// The cap on one measure: a line count, a byte count, a message, or a mix.
/// A scalar in YAML is the line count; a map spells out the fields.
///
/// The struct is `#[non_exhaustive]`; build it with [`Cap::new`].
#[derive(Debug, Clone, Default, PartialEq, Eq)]
#[non_exhaustive]
pub struct Cap {
    /// The line cap, if any.
    pub lines: Option<u64>,
    /// The byte cap, if any.
    pub bytes: Option<u64>,
    /// The message reported when the cap breaches.
    pub message: Option<String>,
}

impl Cap {
    /// A line-only cap.
    #[must_use]
    pub const fn lines(lines: u64) -> Self {
        Self {
            lines: Some(lines),
            bytes: None,
            message: None,
        }
    }

    /// A byte-only cap.
    #[must_use]
    pub const fn bytes(bytes: u64) -> Self {
        Self {
            lines: None,
            bytes: Some(bytes),
            message: None,
        }
    }

    /// A cap from its optional line and byte fields.
    #[must_use]
    pub const fn new(lines: Option<u64>, bytes: Option<u64>) -> Self {
        Self {
            lines,
            bytes,
            message: None,
        }
    }

    /// Whether the cap sets neither a line nor a byte count.
    #[must_use]
    pub const fn is_empty(&self) -> bool {
        self.lines.is_none() && self.bytes.is_none()
    }

    /// This cap over `base`: a count set here wins, an unset one keeps `base`.
    ///
    /// The message never inherits: a rule that changes a cap owns its message,
    /// and an omitted one falls back to the scope default, not to a broader cap.
    #[must_use]
    pub fn overlay(self, base: &Self) -> Self {
        Self {
            lines: self.lines.or(base.lines),
            bytes: self.bytes.or(base.bytes),
            message: self.message,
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
        if let Some(message) = &self.message {
            map.serialize_entry("message", message)?;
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
            "description": "One measure's cap: a line count, or a map with `lines`, `bytes` and an optional `message`.",
            "oneOf": [
                {
                    "description": "A line count, shorthand for `lines`.",
                    "type": "integer",
                    "format": "uint64",
                    "minimum": 0
                },
                {
                    "description": "Line and/or byte counts, with an optional breach message.",
                    "type": "object",
                    "properties": {
                        "lines": {
                            "description": "The line cap.",
                            "type": "integer",
                            "format": "uint64",
                            "minimum": 0
                        },
                        "bytes": {
                            "description": "The byte cap.",
                            "type": "integer",
                            "format": "uint64",
                            "minimum": 0
                        },
                        "message": {
                            "description": "The message reported when the cap breaches; a rule that changes a cap owns its message.",
                            "type": "string"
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

/// One cap-set entry: `false` disables the measure, a value caps it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CapValue {
    /// The measure is not capped.
    Off,
    /// A line cap, a byte cap, or both, with an optional message.
    Limited(Cap),
}

impl CapValue {
    /// The cap when the measure is capped, `None` for `false`.
    #[must_use]
    pub fn cap(&self) -> Option<&Cap> {
        match self {
            Self::Off => None,
            Self::Limited(cap) => Some(cap),
        }
    }

    /// This value over `base`: `false` wins, else the caps overlay.
    #[must_use]
    pub fn overlay(self, base: Self) -> Self {
        match self {
            Self::Off => Self::Off,
            Self::Limited(cap) => Self::Limited(match base {
                Self::Off => cap,
                Self::Limited(base) => cap.overlay(&base),
            }),
        }
    }
}

impl From<Cap> for CapValue {
    fn from(cap: Cap) -> Self {
        Self::Limited(cap)
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct CapFields {
    #[serde(default)]
    lines: Option<u64>,
    #[serde(default)]
    bytes: Option<u64>,
    #[serde(default)]
    message: Option<String>,
}

impl<'de> Deserialize<'de> for CapValue {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        deserializer.deserialize_any(CapValueVisitor)
    }
}

struct CapValueVisitor;

impl<'de> Visitor<'de> for CapValueVisitor {
    type Value = CapValue;

    fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("`false`, a line count, or a map of `lines`, `bytes` and `message`")
    }

    fn visit_bool<E>(self, value: bool) -> Result<Self::Value, E>
    where
        E: de::Error,
    {
        if value {
            Err(E::custom(
                "`true` is not a cap; write a line count, a map, or `false`",
            ))
        } else {
            Ok(CapValue::Off)
        }
    }

    fn visit_u64<E>(self, lines: u64) -> Result<Self::Value, E>
    where
        E: de::Error,
    {
        Ok(CapValue::Limited(Cap::lines(lines)))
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
        let fields = CapFields::deserialize(de::value::MapAccessDeserializer::new(map))?;
        Ok(CapValue::Limited(Cap {
            lines: fields.lines,
            bytes: fields.bytes,
            message: fields.message,
        }))
    }
}

impl Serialize for CapValue {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        match self {
            Self::Off => serializer.serialize_bool(false),
            Self::Limited(cap) => cap.serialize(serializer),
        }
    }
}

impl JsonSchema for CapValue {
    fn schema_name() -> Cow<'static, str> {
        "CapValue".into()
    }

    fn inline_schema() -> bool {
        true
    }

    fn json_schema(generator: &mut SchemaGenerator) -> Schema {
        let cap = generator.subschema_for::<Cap>();
        serde_json::json!({
            "description": "One measure's cap: `false` disables it, otherwise a line count or a `{lines, bytes, message}` map.",
            "oneOf": [
                {
                    "description": "The measure is not capped.",
                    "type": "boolean",
                    "const": false
                },
                cap.as_value().clone()
            ]
        })
        .try_into()
        .expect("valid cap value schema")
    }
}

/// Caps keyed by measure name: `file`, the built-in comment measures and any
/// custom scope. Open so custom scopes fit without a schema change.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct CapSet(BTreeMap<String, CapValue>);

impl CapSet {
    /// The built-in base: `{ file: 500 }`.
    #[must_use]
    pub fn builtin() -> Self {
        let mut caps = Self::default();
        caps.insert("file", CapValue::Limited(Cap::lines(super::DEFAULT_LIMIT)));
        caps
    }

    /// The cap for `name`, or `None` when the set names no such measure.
    #[must_use]
    pub fn get(&self, name: &str) -> Option<&CapValue> {
        self.0.get(name)
    }

    /// Whether the set names no measure at all.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    /// How many measures the set names.
    #[must_use]
    pub fn len(&self) -> usize {
        self.0.len()
    }

    /// Adds or replaces the cap for `name`.
    pub fn insert(&mut self, name: impl Into<String>, value: CapValue) -> Option<CapValue> {
        self.0.insert(name.into(), value)
    }

    /// Iterates the measures in name order.
    pub fn iter(&self) -> impl Iterator<Item = (&String, &CapValue)> {
        self.0.iter()
    }
}

impl<'a> IntoIterator for &'a CapSet {
    type Item = (&'a String, &'a CapValue);
    type IntoIter = std::collections::btree_map::Iter<'a, String, CapValue>;

    fn into_iter(self) -> Self::IntoIter {
        self.0.iter()
    }
}

impl FromIterator<(String, CapValue)> for CapSet {
    fn from_iter<T: IntoIterator<Item = (String, CapValue)>>(iter: T) -> Self {
        Self(iter.into_iter().collect())
    }
}

impl<'de> Deserialize<'de> for CapSet {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        deserializer.deserialize_any(CapSetVisitor)
    }
}

struct CapSetVisitor;

impl<'de> Visitor<'de> for CapSetVisitor {
    type Value = CapSet;

    fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("`false`, a line count, or a map of measures to caps")
    }

    fn visit_bool<E>(self, value: bool) -> Result<Self::Value, E>
    where
        E: de::Error,
    {
        if value {
            Err(E::custom(
                "`true` is not a cap set; write a line count, a map, or `false`",
            ))
        } else {
            Ok(CapSet::default())
        }
    }

    fn visit_u64<E>(self, lines: u64) -> Result<Self::Value, E>
    where
        E: de::Error,
    {
        Ok(std::iter::once(("file".to_owned(), CapValue::Limited(Cap::lines(lines)))).collect())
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
        let caps =
            BTreeMap::<String, CapValue>::deserialize(de::value::MapAccessDeserializer::new(map))?;
        Ok(CapSet(caps))
    }
}

impl Serialize for CapSet {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        if self.0.is_empty() {
            serializer.serialize_bool(false)
        } else {
            self.0.serialize(serializer)
        }
    }
}

impl JsonSchema for CapSet {
    fn schema_name() -> Cow<'static, str> {
        "CapSet".into()
    }

    fn inline_schema() -> bool {
        true
    }

    fn json_schema(generator: &mut SchemaGenerator) -> Schema {
        let value = generator.subschema_for::<CapValue>();
        serde_json::json!({
            "description": "Caps keyed by measure: `file`, the built-in comment measures or a custom scope. `false` stands for an empty set.",
            "oneOf": [
                {
                    "description": "The empty set.",
                    "type": "boolean",
                    "const": false
                },
                {
                    "description": "A line count for `file`, shorthand for `{file: {lines: N}}`.",
                    "type": "integer",
                    "format": "uint64",
                    "minimum": 0
                },
                {
                    "description": "A map of measure names to caps.",
                    "type": "object",
                    "additionalProperties": value.as_value().clone(),
                    "minProperties": 1
                }
            ]
        })
        .try_into()
        .expect("valid cap set schema")
    }
}

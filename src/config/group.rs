//! `groups`: named lists of file selectors.

use std::collections::BTreeMap;

use anyhow::{Context as _, Result, bail};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use super::compile_pattern;

/// One file selector: `path` and `language` together are AND.
#[derive(Debug, Clone, Default, Deserialize, Serialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Selector {
    /// A positive `.gitignore` line, matched from the config's `root`.
    #[serde(default)]
    pub path: Option<String>,
    /// A tokei language name, e.g. `Rust` or `Plain Text`.
    #[serde(default)]
    pub language: Option<String>,
}

/// A named group: any selector matching selects the file.
pub type Group = Vec<Selector>;

/// Whether `name` is a valid group name in a `where` expression.
#[must_use]
pub fn is_name(name: &str) -> bool {
    let mut chars = name.chars();
    let Some(first) = chars.next() else {
        return false;
    };
    (first.is_ascii_alphabetic() || first == '_')
        && chars.all(|ch| ch.is_ascii_alphanumeric() || ch == '_')
}

/// Validates group names, selectors and their path patterns.
///
/// # Errors
/// Fails on an invalid or reserved name, an empty group or selector, an empty
/// language, or a path [`compile_pattern`] rejects.
pub fn validate(groups: &BTreeMap<String, Group>) -> Result<()> {
    for (name, selectors) in groups {
        if !is_name(name) {
            bail!("group {name:?} must match `[A-Za-z_][A-Za-z0-9_]*`");
        }
        if matches!(name.as_str(), "languages" | "true" | "false") {
            bail!("group name {name:?} is reserved");
        }
        if selectors.is_empty() {
            bail!("group {name:?} selects nothing; give it at least one selector");
        }
        for (idx, selector) in selectors.iter().enumerate() {
            let location = format!("group {name:?} selector #{}", idx + 1);
            if selector.path.is_none() && selector.language.is_none() {
                bail!("{location} needs `path` or `language`");
            }
            if let Some(language) = &selector.language
                && language.trim().is_empty()
            {
                bail!("{location}: `language` is empty");
            }
            if let Some(path) = &selector.path {
                compile_pattern(path).with_context(|| format!("{location}: invalid path"))?;
            }
        }
    }
    Ok(())
}

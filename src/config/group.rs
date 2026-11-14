//! `groups`: named lists of file selectors.

use std::borrow::Cow;
use std::collections::BTreeMap;
use std::path::{Component, Path, PathBuf};

use anyhow::{Context as _, Result, anyhow, bail};
use ignore::gitignore::Gitignore;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use tokei::LanguageType;

use super::compile_pattern;

/// One file selector. `path` and `language` in one selector are AND; entries in
/// a group are OR.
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

/// A group with its patterns compiled and languages canonicalized.
#[derive(Debug, Clone)]
pub struct CompiledGroup {
    selectors: Vec<CompiledSelector>,
}

#[derive(Debug, Clone)]
struct CompiledSelector {
    path: Option<Gitignore>,
    language: Option<LanguageType>,
    /// The selector as written in the config, for an explanation.
    description: String,
}

impl CompiledGroup {
    /// Compiles selectors: paths become `.gitignore` matchers, languages types.
    ///
    /// # Errors
    /// Fails on an empty or invalid selector, path or language.
    pub fn compile(group: &Group) -> Result<Self> {
        let mut selectors = Vec::with_capacity(group.len());
        for (idx, selector) in group.iter().enumerate() {
            let location = format!("selector #{}", idx + 1);
            selectors.push(selector.compile(&location)?);
        }
        Ok(Self { selectors })
    }

    /// Whether any selector matches: a selector's `path` and `language` are
    /// AND, and list entries are OR.
    #[must_use]
    pub fn matches(&self, path: &Path, language: &str) -> bool {
        let path = lexical(path);
        self.selectors
            .iter()
            .any(|selector| selector.matches(&path, language))
    }

    /// The first selector that matches, rendered for an explanation.
    #[must_use]
    pub fn matching_selector(&self, path: &Path, language: &str) -> Option<&str> {
        let path = lexical(path);
        self.selectors
            .iter()
            .find(|selector| selector.matches(&path, language))
            .map(|selector| selector.description.as_str())
    }
}

/// `path` without `.` components, so a virtual path matches as written.
fn lexical(path: &Path) -> Cow<'_, Path> {
    if !path
        .components()
        .any(|component| matches!(component, Component::CurDir))
    {
        return Cow::Borrowed(path);
    }
    let mut normalized = PathBuf::new();
    for component in path.components() {
        if !matches!(component, Component::CurDir) {
            normalized.push(component);
        }
    }
    Cow::Owned(normalized)
}

impl Selector {
    fn compile(&self, location: &str) -> Result<CompiledSelector> {
        if self.path.is_none() && self.language.is_none() {
            bail!("{location} needs `path` or `language`");
        }
        let path = self
            .path
            .as_deref()
            .map(|pattern| {
                compile_pattern(pattern).with_context(|| format!("{location}: invalid path"))
            })
            .transpose()?;
        let language = self
            .language
            .as_deref()
            .map(|language| {
                let language = language.trim();
                if language.is_empty() {
                    bail!("{location}: `language` is empty");
                }
                language.parse::<LanguageType>().map_err(|_| {
                    anyhow!(
                        "{location}: unknown language {language:?}; use a tokei name \
                         such as Rust, C# or Plain Text"
                    )
                })
            })
            .transpose()?;
        let mut parts = Vec::new();
        if let Some(pattern) = &self.path {
            parts.push(format!("path {pattern:?}"));
        }
        if let Some(language) = &language {
            parts.push(format!("language {}", language.name()));
        }
        Ok(CompiledSelector {
            path,
            language,
            description: parts.join(" and "),
        })
    }
}

impl CompiledSelector {
    fn matches(&self, path: &Path, language: &str) -> bool {
        let language_matches = self
            .language
            .is_none_or(|expected| expected.name() == language);
        let path_matches = self
            .path
            .as_ref()
            .is_none_or(|matcher| matcher.matched_path_or_any_parents(path, false).is_ignore());
        language_matches && path_matches
    }
}

/// A group selecting one tokei language, for a CLI `--limit LANG=N`.
#[must_use]
pub fn for_language(language: &str) -> Group {
    vec![Selector {
        path: None,
        language: Some(language.to_owned()),
    }]
}

/// A group selecting the files one `.gitignore` pattern matches.
#[must_use]
pub fn for_path(pattern: &str) -> Group {
    vec![Selector {
        path: Some(pattern.to_owned()),
        language: None,
    }]
}

/// A group selecting every file, for a bare CLI `--limit`.
#[must_use]
pub fn for_all_files() -> Group {
    vec![Selector {
        path: Some("**".to_owned()),
        language: None,
    }]
}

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

/// Validates group names, selectors and path patterns.
///
/// # Errors
/// Fails on an invalid or reserved name, an empty group, or a selector `CompiledGroup::compile` rejects.
pub fn validate(groups: &BTreeMap<String, Group>) -> Result<()> {
    for (name, group) in groups {
        if !is_name(name) {
            bail!("group {name:?} must match `[A-Za-z_][A-Za-z0-9_]*`");
        }
        if matches!(name.as_str(), "languages" | "true" | "false") {
            bail!("group name {name:?} is reserved");
        }
        if group.is_empty() {
            bail!("group {name:?} selects nothing; give it at least one selector");
        }
        CompiledGroup::compile(group).with_context(|| format!("group {name:?}"))?;
    }
    Ok(())
}

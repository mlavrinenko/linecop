//! The one resolver: `default` caps, rules in order, terminal `ignore`.

use std::borrow::Cow;
use std::collections::BTreeMap;
use std::path::Path;

use anyhow::{Context as _, Result};
use evalexpr::{DefaultNumericTypes, Node, Operator, build_operator_tree};

use super::expr::language_for_alias;
use super::{Apply, Cap, CapSet, CapValue, CompiledGroup, Config, Count, ResolvedScope, Rule};

/// What a file resolves to under the rules.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Resolution {
    /// A matching rule applied `ignore`; the file is not checked.
    Ignored,
    /// The effective caps after every matching rule.
    Capped(EffectiveCaps),
}

/// What set an effective cap.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CapSource {
    /// The top-level `default` cap set.
    Default,
    /// A named restriction applied by a matching rule.
    Restriction(String),
}

/// One effective cap with its provenance and resolved scope.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EffectiveCap {
    /// The effective value; `Off` when a rule disabled the measure.
    pub value: CapValue,
    /// The entry that last set this measure.
    pub source: CapSource,
    /// The resolved scope for the measure; `None` for `file`.
    pub scope: Option<ResolvedScope>,
    /// The message to report when the cap sets none: the scope's default, or
    /// `scopes.file.message` for `file`.
    fallback_message: Option<String>,
}

impl EffectiveCap {
    /// The cap when the measure is limited, `None` when disabled.
    #[must_use]
    pub fn cap(&self) -> Option<&Cap> {
        self.value.cap()
    }

    /// The message to report: the cap's own, else the measure's default.
    #[must_use]
    pub fn message(&self) -> Option<&str> {
        match &self.value {
            CapValue::Off => None,
            CapValue::Limited(cap) => cap.message.as_deref().or(self.fallback_message.as_deref()),
        }
    }
}

/// The caps in force for one file, with sources and resolved scopes.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct EffectiveCaps {
    caps: BTreeMap<String, EffectiveCap>,
}

impl EffectiveCaps {
    /// Resolves every cap's source and scope.
    fn new(config: &Config, caps: &CapSet, sources: &BTreeMap<String, CapSource>) -> Self {
        let caps = caps
            .iter()
            .map(|(name, value)| {
                let source = sources.get(name).cloned().unwrap_or(CapSource::Default);
                let scope = config.scope(name);
                let fallback_message = if name == "file" {
                    config.file_message().map(str::to_owned)
                } else {
                    scope.as_ref().map(|scope| scope.message.clone())
                };
                (
                    name.clone(),
                    EffectiveCap {
                        value: value.clone(),
                        source,
                        scope,
                        fallback_message,
                    },
                )
            })
            .collect();
        Self { caps }
    }

    /// The effective entry for `name`, disabled measures included.
    #[must_use]
    pub fn get(&self, name: &str) -> Option<&EffectiveCap> {
        self.caps.get(name)
    }

    /// The cap for `name`, `None` when unset or disabled.
    #[must_use]
    pub fn cap(&self, name: &str) -> Option<&Cap> {
        self.get(name)?.cap()
    }

    /// The resolved scope for `name`, `None` for `file` or an unset measure.
    #[must_use]
    pub fn scope(&self, name: &str) -> Option<&ResolvedScope> {
        self.get(name)?.scope.as_ref()
    }

    /// The entry that set `name`, `None` when the cap set names no such measure.
    #[must_use]
    pub fn source(&self, name: &str) -> Option<&CapSource> {
        Some(&self.get(name)?.source)
    }

    /// Every entry in name order, disabled measures included.
    pub fn iter(&self) -> impl Iterator<Item = (&String, &EffectiveCap)> {
        self.caps.iter()
    }

    /// Whether the cap set names no measure.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.caps.is_empty()
    }
}

/// Compiles groups and `where` expressions once, then resolves any file.
#[derive(Debug)]
pub struct Resolver<'a> {
    config: &'a Config,
    groups: BTreeMap<String, CompiledGroup>,
    rules: Vec<CompiledRule<'a>>,
}

#[derive(Debug)]
struct CompiledRule<'a> {
    tree: Node,
    apply: &'a Apply,
}

impl<'a> Resolver<'a> {
    /// Compiles every group and `where` expression in `config`.
    ///
    /// # Errors
    /// Fails when a group does not compile or a `where` expression does not parse.
    pub fn new(config: &'a Config) -> Result<Self> {
        let groups = config
            .groups
            .iter()
            .map(|(name, group)| {
                CompiledGroup::compile(group)
                    .with_context(|| format!("group {name:?}"))
                    .map(|compiled| (name.clone(), compiled))
            })
            .collect::<Result<BTreeMap<_, _>>>()?;
        let rules = config
            .rules
            .iter()
            .enumerate()
            .map(|(idx, rule)| compile_rule(idx, rule))
            .collect::<Result<Vec<_>>>()?;
        Ok(Self {
            config,
            groups,
            rules,
        })
    }

    /// The configured line-count mode.
    #[must_use]
    pub fn count(&self) -> Count {
        self.config.count
    }

    /// Resolves `path` in `language`: start at `default`, overlay every
    /// matching rule's restrictions, and stop at a matching `ignore`.
    #[must_use]
    pub fn resolve(&self, path: &Path, language: &str) -> Resolution {
        match self.match_path(path) {
            Some(path) => self.resolve_matched(&path, language),
            None => Resolution::Capped(self.default_caps()),
        }
    }

    /// Resolves a virtual path lexically, without reading it from disk.
    #[must_use]
    pub fn resolve_virtual(&self, path: &Path, language: &str) -> Resolution {
        match self.match_virtual_path(path) {
            Some(path) => self.resolve_matched(&path, language),
            None => Resolution::Capped(self.default_caps()),
        }
    }

    /// Resolves a matched path against every rule.
    fn resolve_matched(&self, path: &Path, language: &str) -> Resolution {
        let mut caps = self.config.default.clone();
        let mut sources: BTreeMap<String, CapSource> = caps
            .iter()
            .map(|(name, _)| (name.clone(), CapSource::Default))
            .collect();
        for rule in &self.rules {
            if !eval(&rule.tree, &self.groups, path, language) {
                continue;
            }
            match rule.apply {
                Apply::Ignore => return Resolution::Ignored,
                Apply::Restriction(name) => self.overlay(&mut caps, &mut sources, name),
                Apply::Restrictions(names) => {
                    for name in names {
                        self.overlay(&mut caps, &mut sources, name);
                    }
                }
            }
        }
        Resolution::Capped(EffectiveCaps::new(self.config, &caps, &sources))
    }

    /// The default-only caps, used when no group can reach the file.
    fn default_caps(&self) -> EffectiveCaps {
        let caps = &self.config.default;
        let sources = caps
            .iter()
            .map(|(name, _)| (name.clone(), CapSource::Default))
            .collect();
        EffectiveCaps::new(self.config, caps, &sources)
    }

    /// The path a group matches: relative to the config's `base_dir` when the
    /// file lies under it. A file outside that tree matches no group, as a
    /// `.gitignore` never reaches outside its own directory; a synthetic path
    /// that does not exist is matched as written, for library callers.
    fn match_path<'p>(&self, path: &'p Path) -> Option<Cow<'p, Path>> {
        let Some(base) = self.config.base_dir.as_deref() else {
            return Some(Cow::Borrowed(path));
        };
        if let Ok(rest) = path.strip_prefix(base) {
            return Some(Cow::Borrowed(rest));
        }
        match path.canonicalize() {
            Ok(canonical) => canonical
                .strip_prefix(base)
                .ok()
                .map(|rest| Cow::Owned(rest.to_path_buf())),
            Err(_) => Some(Cow::Borrowed(path)),
        }
    }

    /// The path a virtual file matches: under `base_dir`, or as written.
    fn match_virtual_path<'p>(&self, path: &'p Path) -> Option<Cow<'p, Path>> {
        let Some(base) = self.config.base_dir.as_deref() else {
            return path.is_relative().then_some(Cow::Borrowed(path));
        };
        if let Ok(rest) = path.strip_prefix(base) {
            return Some(Cow::Borrowed(rest));
        }
        path.is_relative().then_some(Cow::Borrowed(path))
    }

    /// Overlays one restriction field by field and records its provenance.
    fn overlay(&self, caps: &mut CapSet, sources: &mut BTreeMap<String, CapSource>, name: &str) {
        let Some(restriction) = self.config.restrictions.get(name) else {
            return;
        };
        for (measure, value) in restriction {
            let merged = caps
                .get(measure)
                .map_or_else(|| value.clone(), |base| value.clone().overlay(base.clone()));
            caps.insert(measure.clone(), merged);
            sources.insert(measure.clone(), CapSource::Restriction(name.to_owned()));
        }
    }
}

fn compile_rule(idx: usize, rule: &Rule) -> Result<CompiledRule<'_>> {
    let source = rule.r#where.trim();
    let tree = build_operator_tree::<DefaultNumericTypes>(source)
        .with_context(|| format!("rule #{}: invalid `where` expression {source:?}", idx + 1))?;
    Ok(CompiledRule {
        tree,
        apply: &rule.apply,
    })
}

/// Evaluates a validated `where` tree against one file.
fn eval(
    node: &Node,
    groups: &BTreeMap<String, CompiledGroup>,
    path: &Path,
    language: &str,
) -> bool {
    match node.operator() {
        Operator::RootNode => single(node).is_some_and(|inner| eval(inner, groups, path, language)),
        Operator::Not => single(node).is_some_and(|inner| !eval(inner, groups, path, language)),
        Operator::And => pair(node).is_some_and(|(left, right)| {
            eval(left, groups, path, language) && eval(right, groups, path, language)
        }),
        Operator::Or => pair(node).is_some_and(|(left, right)| {
            eval(left, groups, path, language) || eval(right, groups, path, language)
        }),
        Operator::VariableIdentifierRead { identifier } => {
            variable(identifier, groups, path, language)
        }
        _ => false,
    }
}

fn single(node: &Node) -> Option<&Node> {
    match node.children() {
        [child] => Some(child),
        _ => None,
    }
}

fn pair(node: &Node) -> Option<(&Node, &Node)> {
    match node.children() {
        [left, right] => Some((left, right)),
        _ => None,
    }
}

fn variable(
    identifier: &str,
    groups: &BTreeMap<String, CompiledGroup>,
    path: &Path,
    language: &str,
) -> bool {
    if let Some((namespace, name)) = identifier.split_once('.') {
        return namespace == "languages"
            && language_for_alias(name).is_some_and(|expected| expected.name() == language);
    }
    groups
        .get(identifier)
        .is_some_and(|group| group.matches(path, language))
}

//! The one resolver: `default` caps, rules in order, terminal `ignore`.

use std::borrow::Cow;
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use anyhow::{Context as _, Result};
use evalexpr::{DefaultNumericTypes, Node, Operator, build_operator_tree};

use super::expr::language_for_alias;
use super::{Apply, Cap, CapSet, CapValue, CompiledGroup, Config, Count, ResolvedScope, Rule};

/// What a file resolves to under the rules.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Resolution {
    Ignored,
    Capped(EffectiveCaps),
}

/// What set an effective cap.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CapSource {
    Default,
    Restriction(String),
}

/// A group in a matching rule's `where` expression that selected the file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MatchedGroup {
    pub name: String,
    pub selector: String,
}

/// One restriction a matching rule applied, with the caps it set.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MatchedRestriction {
    pub name: String,
    pub caps: CapSet,
}

/// One matching rule with the selectors that matched and the restrictions it applied.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MatchedRule {
    pub number: usize,
    pub r#where: String,
    pub apply: Apply,
    pub groups: Vec<MatchedGroup>,
    pub restrictions: Vec<MatchedRestriction>,
}

/// The whole chain that decides one file's caps.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Explanation {
    pub count: Count,
    pub default: CapSet,
    pub rules: Vec<MatchedRule>,
    pub resolution: Resolution,
}

/// One effective cap with its provenance and resolved scope.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EffectiveCap {
    pub value: CapValue,
    pub source: CapSource,
    pub scope: Option<ResolvedScope>,
    /// The message when the cap sets none, for `file` or the scope.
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

    #[must_use]
    pub fn source(&self, name: &str) -> Option<&CapSource> {
        Some(&self.get(name)?.source)
    }

    /// Every entry in name order, disabled measures included.
    pub fn iter(&self) -> impl Iterator<Item = (&String, &EffectiveCap)> {
        self.caps.iter()
    }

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
    r#where: &'a str,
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
            Some(path) => self.walk(&path, language, false).0,
            None => Resolution::Capped(self.default_caps()),
        }
    }

    /// Resolves a virtual path lexically, without reading it from disk.
    #[must_use]
    pub fn resolve_virtual(&self, path: &Path, language: &str) -> Resolution {
        match self.match_virtual_path(path) {
            Some(path) => self.walk(&path, language, false).0,
            None => Resolution::Capped(self.default_caps()),
        }
    }

    /// Resolves `path` and records the chain that decided it.
    #[must_use]
    pub fn explain(&self, path: &Path, language: &str) -> Explanation {
        let (resolution, rules) = match self.match_path(path) {
            Some(path) => self.walk(&path, language, true),
            None => (Resolution::Capped(self.default_caps()), Vec::new()),
        };
        Explanation {
            count: self.count(),
            default: self.config.default.clone(),
            rules,
            resolution,
        }
    }

    /// Walks the rules from `default`, recording provenance when `traced`.
    fn walk(&self, path: &Path, language: &str, traced: bool) -> (Resolution, Vec<MatchedRule>) {
        let mut caps = self.config.default.clone();
        let mut sources: BTreeMap<String, CapSource> = caps
            .iter()
            .map(|(name, _)| (name.clone(), CapSource::Default))
            .collect();
        let mut matched = Vec::new();
        for (idx, rule) in self.rules.iter().enumerate() {
            if !eval(&rule.tree, &self.groups, path, language) {
                continue;
            }
            if traced {
                matched.push(self.matched_rule(idx, rule, path, language));
            }
            match rule.apply {
                Apply::Ignore => return (Resolution::Ignored, matched),
                Apply::Restriction(name) => self.overlay(&mut caps, &mut sources, name),
                Apply::Restrictions(names) => {
                    for name in names {
                        self.overlay(&mut caps, &mut sources, name);
                    }
                }
            }
        }
        (
            Resolution::Capped(EffectiveCaps::new(self.config, &caps, &sources)),
            matched,
        )
    }

    /// The provenance of one matching rule.
    fn matched_rule(
        &self,
        idx: usize,
        rule: &CompiledRule<'_>,
        path: &Path,
        language: &str,
    ) -> MatchedRule {
        let restrictions = applied_restrictions(rule.apply)
            .into_iter()
            .filter_map(|name| {
                self.config
                    .restrictions
                    .get(name)
                    .map(|caps| MatchedRestriction {
                        name: name.to_owned(),
                        caps: caps.clone(),
                    })
            })
            .collect();
        MatchedRule {
            number: idx + 1,
            r#where: rule.r#where.to_owned(),
            apply: rule.apply.clone(),
            groups: self.matched_groups(&rule.tree, path, language),
            restrictions,
        }
    }

    /// Every group in the rule's expression that selected the file.
    fn matched_groups(&self, tree: &Node, path: &Path, language: &str) -> Vec<MatchedGroup> {
        let mut names = BTreeSet::new();
        collect_groups(tree, &mut names);
        names
            .into_iter()
            .filter_map(|name| {
                let group = self.groups.get(name)?;
                let selector = group.matching_selector(path, language)?;
                Some(MatchedGroup {
                    name: name.to_owned(),
                    selector: selector.to_owned(),
                })
            })
            .collect()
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

    /// The path a group matches: relative to `base_dir` when the file lies
    /// under it, else as written for a library caller's synthetic path.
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
        r#where: source,
        apply: &rule.apply,
    })
}

/// The restriction names a rule applies, in order.
fn applied_restrictions(apply: &Apply) -> Vec<&str> {
    match apply {
        Apply::Ignore => Vec::new(),
        Apply::Restriction(name) => vec![name.as_str()],
        Apply::Restrictions(names) => names.iter().map(String::as_str).collect(),
    }
}

/// Collects the group names a `where` tree reads, ignoring `languages.<name>`.
fn collect_groups<'a>(node: &'a Node, names: &mut BTreeSet<&'a str>) {
    if let Operator::VariableIdentifierRead { identifier } = node.operator()
        && !identifier.contains('.')
    {
        names.insert(identifier);
    }
    for child in node.children() {
        collect_groups(child, names);
    }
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

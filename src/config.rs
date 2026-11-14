//! The configuration model: caps, scopes, groups, restrictions and rules.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::str::FromStr;

use anyhow::{Context, Result, anyhow, bail};
use ignore::gitignore::{Gitignore, GitignoreBuilder};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use tokei::LanguageType;

mod cap;
mod explanation;
mod expr;
mod group;
mod resolve;
mod restriction;
mod rule;
mod scope;
#[cfg(test)]
mod tests;

pub use cap::{Cap, CapSet, CapValue};
pub use explanation::{Explanation, MatchedGroup, MatchedRestriction, MatchedRule};
pub use group::{CompiledGroup, Group, Selector};
pub use resolve::{CapSource, EffectiveCap, EffectiveCaps, Resolution, Resolver};
pub use restriction::Restriction;
pub use rule::{Apply, Rule};
pub use scope::{Gap, ResolvedScope, Scope, Select};

/// The default line limit applied to all files when no config file is found.
pub const DEFAULT_LIMIT: u64 = 500;

/// What lines to count when checking caps.
#[derive(
    Debug, Default, Clone, Copy, PartialEq, Eq, Deserialize, Serialize, JsonSchema, clap::ValueEnum,
)]
#[serde(rename_all = "kebab-case")]
pub enum Count {
    /// Count all lines (code + comments + blanks).
    #[default]
    Total,
    /// Count only code lines.
    Code,
    /// Count code + comment lines (exclude blanks).
    CodeComments,
}

/// One `--limit [LANG=]LINES` value: a line cap for one language or every file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Limit {
    /// The language to cap, or `None` for every file.
    pub language: Option<String>,
    /// The line cap.
    pub lines: u64,
}

impl FromStr for Limit {
    type Err = String;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        let value = value.trim();
        let (language, lines) = match value.split_once('=') {
            Some((language, lines)) => (Some(language.trim()), lines.trim()),
            None => (None, value),
        };
        let lines = lines
            .parse::<u64>()
            .map_err(|_| format!("invalid --limit value {value:?}: expected [LANG=]LINES"))?;
        let language = language
            .map(|name| {
                if name.is_empty() {
                    return Err(format!(
                        "invalid --limit value {value:?}: the language before `=` is empty"
                    ));
                }
                name.parse::<tokei::LanguageType>()
                    .map(|language| language.name().to_owned())
                    .map_err(|_| {
                        format!(
                            "invalid --limit value {value:?}: unknown language {name:?}; \
                             use a tokei name such as Rust, C# or Plain Text"
                        )
                    })
            })
            .transpose()?;
        Ok(Self { language, lines })
    }
}

/// The linecop configuration, format version 1.
#[derive(Debug, Clone, Deserialize, Serialize, JsonSchema)]
#[serde(deny_unknown_fields)]
#[non_exhaustive]
pub struct Config {
    /// The config format version; defaults to `1`.
    #[serde(default = "default_version")]
    #[schemars(extend("const" = 1))]
    pub version: u8,
    /// What the file gauge counts: `total` (default), `code` or `code-comments`.
    #[serde(default)]
    pub count: Count,
    /// The base cap set. Omitted keeps `{file: 500}`; `false` starts empty, a map replaces it.
    #[serde(default = "default_base")]
    pub default: CapSet,
    /// Named partial cap sets a rule may apply; each value is a cap set, never `false`.
    #[serde(default)]
    #[schemars(schema_with = "restriction::schema")]
    pub restrictions: BTreeMap<String, Restriction>,
    /// Named lists of selectors a `where` expression may use; `path` and `language` are AND.
    #[serde(default)]
    pub groups: BTreeMap<String, Group>,
    /// Ordered rules; every match overlays its restrictions, and `ignore` stops the file.
    #[serde(default)]
    pub rules: Vec<Rule>,
    /// Measure definitions; the built-ins are `comment-block` and `comment-lines`.
    #[serde(default)]
    pub scopes: BTreeMap<String, Scope>,
    /// The directory this config describes, relative to the config file.
    #[serde(default)]
    pub root: Option<PathBuf>,
    /// Scan dot-prefixed paths (default: false); VCS metadata stays excluded.
    #[serde(default)]
    pub hidden: bool,
    /// The resolved `root`; `None` matches group paths as scanned.
    #[serde(skip)]
    #[schemars(skip)]
    pub base_dir: Option<PathBuf>,
}

impl Config {
    fn file_message(&self) -> Option<&str> {
        self.scopes
            .get("file")
            .and_then(|scope| scope.message.as_deref())
    }
}

fn default_version() -> u8 {
    1
}

fn default_base() -> CapSet {
    CapSet::builtin()
}

impl Config {
    /// Creates the default config: `{file: 500}` and no rules.
    #[must_use]
    pub fn fallback() -> Self {
        Self {
            version: 1,
            count: Count::default(),
            default: CapSet::builtin(),
            restrictions: BTreeMap::new(),
            groups: BTreeMap::new(),
            rules: Vec::new(),
            scopes: BTreeMap::new(),
            root: None,
            hidden: false,
            base_dir: None,
        }
    }
}

/// Loads and validates a config; `root` resolves from the file's directory.
/// # Errors
/// Fails if the file is unreadable, invalid, or `root` is no directory.
pub fn load(path: &Path) -> Result<Config> {
    let contents = std::fs::read_to_string(path)
        .with_context(|| format!("failed to read config file: {}", path.display()))?;
    let config: Config = serde_yml::from_str(&contents)
        .with_context(|| format!("failed to parse config file: {}", path.display()))?;
    validate(&config)?;
    let canonical = path
        .canonicalize()
        .with_context(|| format!("failed to resolve config file: {}", path.display()))?;
    let location = path.display().to_string();
    prepare(config, canonical.parent(), &location)
}

/// Loads a config from stdin, rooted at the working directory.
/// # Errors
/// Fails if stdin is unreadable, invalid, or its `root` is no directory.
pub fn load_stdin() -> Result<Config> {
    let contents =
        std::io::read_to_string(std::io::stdin()).context("failed to read config from stdin")?;
    let config: Config =
        serde_yml::from_str(&contents).context("failed to parse config from stdin")?;
    validate(&config)?;
    let cwd = std::env::current_dir().context("failed to resolve the working directory")?;
    prepare(config, Some(&cwd), "stdin")
}

fn prepare(mut config: Config, dir: Option<&Path>, location: &str) -> Result<Config> {
    config.base_dir = match (&config.root, dir) {
        (Some(root), Some(dir)) => Some(
            dir.join(root)
                .canonicalize()
                .ok()
                .filter(|resolved| resolved.is_dir())
                .with_context(|| format!("root {root:?} in {location} is no directory"))?,
        ),
        (_, Some(dir)) => Some(std::fs::canonicalize(dir)?),
        (_, None) => None,
    };
    Ok(config)
}

/// Validates the version, scopes, cap sets, groups and rules.
/// # Errors
/// Fails for any invalid version, scope, cap-set key or cap, group, or rule.
pub fn validate(config: &Config) -> Result<()> {
    if config.version != 1 {
        bail!(
            "unsupported config version {}; this linecop reads version 1",
            config.version
        );
    }
    validate_scopes(config)?;
    restriction::validate_cap_set(config, &config.default, "default")?;
    restriction::validate_restrictions(config)?;
    group::validate(&config.groups)?;
    rule::validate(config)?;
    expr::validate(config)
}

/// Appends CLI limits and ignores after the config's rules.
/// # Errors
/// Fails on two bare limits, a repeated language or a bad pattern.
pub fn apply_cli(config: &mut Config, limits: &[Limit], ignores: &[String]) -> Result<()> {
    let CliLimits { bare, named } = split_limits(limits)?;
    let mut used: BTreeSet<String> = config
        .groups
        .keys()
        .chain(config.restrictions.keys())
        .cloned()
        .collect();
    let mut groups = Vec::new();
    let mut restrictions = Vec::new();
    let mut rules = Vec::new();

    if let Some(lines) = bare {
        let name = fresh_name(&mut used, "_cli_limit_");
        let group = group::for_all_files();
        CompiledGroup::compile(&group)?;
        restrictions.push((name.clone(), file_limit(lines)));
        groups.push((name.clone(), group));
        rules.push(Rule {
            r#where: name.clone(),
            apply: Apply::Restriction(name),
        });
    }

    for (language, lines) in named {
        let name = fresh_name(&mut used, "_cli_limit_");
        let group = group::for_language(language);
        CompiledGroup::compile(&group).with_context(|| format!("--limit {language}={lines}"))?;
        restrictions.push((name.clone(), file_limit(lines)));
        groups.push((name.clone(), group));
        rules.push(Rule {
            r#where: name.clone(),
            apply: Apply::Restriction(name),
        });
    }

    for pattern in ignores {
        let name = fresh_name(&mut used, "_cli_ignore_");
        let group = group::for_path(pattern);
        CompiledGroup::compile(&group).with_context(|| format!("--ignore {pattern:?}"))?;
        groups.push((name.clone(), group));
        rules.push(Rule {
            r#where: name,
            apply: Apply::Ignore,
        });
    }

    config.groups.extend(groups);
    config.restrictions.extend(restrictions);
    config.rules.extend(rules);
    validate(config)
}

struct CliLimits<'a> {
    bare: Option<u64>,
    named: Vec<(&'a str, u64)>,
}

fn split_limits(limits: &[Limit]) -> Result<CliLimits<'_>> {
    let mut bare = None;
    let mut named = Vec::new();
    let mut seen = BTreeSet::new();
    for limit in limits {
        match limit.language.as_deref() {
            None => {
                if bare.is_some() {
                    bail!("`--limit` takes one bare value; give a language to cap one");
                }
                bare = Some(limit.lines);
            }
            Some(language) => {
                if !seen.insert(language) {
                    bail!("`--limit` names {language} twice; give each language one limit");
                }
                named.push((language, limit.lines));
            }
        }
    }
    Ok(CliLimits { bare, named })
}

fn fresh_name(used: &mut BTreeSet<String>, prefix: &str) -> String {
    let mut index = 1;
    loop {
        let name = format!("{prefix}{index}");
        if used.insert(name.clone()) {
            return name;
        }
        index += 1;
    }
}

fn file_limit(lines: u64) -> CapSet {
    std::iter::once(("file".to_owned(), CapValue::Limited(Cap::lines(lines)))).collect()
}

fn validate_scopes(config: &Config) -> Result<()> {
    for (name, over) in &config.scopes {
        if name.trim().is_empty() {
            bail!("scope name is empty");
        }
        if let Some(message) = &over.message {
            validate_message(message, &format!("scope {name:?}"))?;
        }
        if name == "file" {
            if over.select.is_some() || over.contains.is_some() || over.gap.is_some() {
                bail!("scope \"file\" measures the whole file and takes only `message`");
            }
            continue;
        }
        let select = match ResolvedScope::builtin(name) {
            Some(base) => match over.select {
                Some(select) if select != base.select => bail!(
                    "scope {name:?} is built in to select {}, so it cannot select {}",
                    base.select.as_str(),
                    select.as_str()
                ),
                Some(select) => select,
                None => base.select,
            },
            None => match over.select {
                Some(select) => {
                    if over.message.is_none() {
                        bail!("custom scope {name:?} needs a `message`");
                    }
                    select
                }
                None => bail!(
                    "custom scope {name:?} needs `select: comment-block` or \
                     `select: comment-lines`"
                ),
            },
        };
        if over.gap.is_some() && select != Select::CommentBlock {
            bail!(
                "scope {name:?}: `gap` applies only to comment blocks, but \
                 it selects {}",
                select.as_str()
            );
        }
    }
    Ok(())
}

fn validate_message(message: &str, location: &str) -> Result<()> {
    if message.trim().is_empty() {
        bail!("{location}: `message` is empty");
    }
    if message.contains('\n') || message.contains('\r') {
        bail!("{location}: `message` must fit on one line");
    }
    Ok(())
}

/// The language for `source`: explicit name, path extension or shebang.
/// Fails on an unknown name, or when nothing names a language.
pub(crate) fn language_for(
    path: &Path,
    source: &[u8],
    explicit: Option<&str>,
) -> Result<LanguageType> {
    if let Some(name) = explicit {
        let name = name.trim();
        if name.is_empty() {
            bail!("language override is empty");
        }
        return name.parse::<LanguageType>().map_err(|_| {
            anyhow!("unknown language {name:?}; use a tokei name such as Rust, C# or Plain Text")
        });
    }
    if let Some(extension) = path.extension().and_then(|extension| extension.to_str())
        && let Some(language) = LanguageType::from_file_extension(extension)
    {
        return Ok(language);
    }
    if let Some(language) = from_shebang(source) {
        return Ok(language);
    }
    bail!(
        "cannot detect a language for {}; pass one explicitly",
        path.display()
    )
}

fn from_shebang(source: &[u8]) -> Option<LanguageType> {
    const READ_LIMIT: usize = 128;
    let first = source.split(|byte| *byte == b'\n').next()?;
    let first = first.get(..first.len().min(READ_LIMIT))?;
    let first = std::str::from_utf8(first).ok()?.trim_end_matches('\r');
    if let Some(language) = exact_shebang(first) {
        return Some(language);
    }
    let command = first.strip_prefix("#!")?;
    let mut words = command.split_whitespace();
    let program = words.next()?;
    let interpreter = if program.ends_with("/env") {
        words.find(|word| !word.starts_with('-'))?
    } else {
        program.rsplit('/').next()?
    };
    interpreter_language(interpreter)
}

fn exact_shebang(line: &str) -> Option<LanguageType> {
    LanguageType::list()
        .iter()
        .find_map(|(language, _)| language.shebangs().contains(&line).then_some(*language))
}

fn interpreter_language(interpreter: &str) -> Option<LanguageType> {
    let bare = interpreter.trim_end_matches(|ch: char| ch.is_ascii_digit());
    for candidate in [interpreter, bare] {
        if let Some(language) = exact_interpreter(candidate) {
            return Some(language);
        }
        if let Ok(language) = candidate.parse::<LanguageType>() {
            return Some(language);
        }
    }
    match interpreter {
        "node" | "nodejs" => Some(LanguageType::JavaScript),
        "deno" => Some(LanguageType::TypeScript),
        "rscript" => Some(LanguageType::R),
        _ => None,
    }
}

fn exact_interpreter(interpreter: &str) -> Option<LanguageType> {
    LanguageType::list().iter().find_map(|(language, _)| {
        language
            .shebangs()
            .iter()
            .any(|shebang| shebang_program(shebang) == Some(interpreter))
            .then_some(*language)
    })
}

fn shebang_program(shebang: &str) -> Option<&str> {
    let command = shebang.strip_prefix("#!")?;
    command.split_whitespace().next()?.rsplit('/').next()
}

/// Compiles a group path as one `.gitignore` line, matched from `root`.
/// # Errors
/// Fails on a pattern gitignore rejects, a `!` negation, or a line that is no pattern.
pub fn compile_pattern(pattern: &str) -> Result<Gitignore> {
    if pattern.starts_with('!') {
        bail!("`!` negation is not supported; groups select positive paths");
    }
    let line = pattern
        .strip_prefix("./")
        .map_or_else(|| pattern.to_owned(), |rest| format!("/{rest}"));
    let mut builder = GitignoreBuilder::new("");
    builder.add_line(None, &line)?;
    let matcher = builder.build()?;
    if matcher.num_ignores() == 0 {
        bail!("matches nothing: empty, or a `#` comment");
    }
    Ok(matcher)
}

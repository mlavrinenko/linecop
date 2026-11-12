use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result, bail};
use ignore::gitignore::{Gitignore, GitignoreBuilder};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use tokei::LanguageType;

mod cap;
mod scope;
#[cfg(test)]
mod tests;

pub use cap::{Cap, ScopeCaps};
pub use scope::{Gap, Per, ResolvedScope, Scope, Select};

/// The default line limit applied to all languages when no config file is found.
pub const DEFAULT_LIMIT: u64 = 500;

/// What lines to count when checking limits.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Deserialize, Serialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub enum CountMode {
    /// Count all lines (code + comments + blanks).
    #[default]
    Total,
    /// Count only code lines.
    Code,
    /// Count code + comment lines (exclude blanks).
    CodeComments,
}

/// A per-path override rule.
#[derive(Debug, Clone, Deserialize, Serialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Override {
    /// A `.gitignore` line, relative to `root` (default: the config file's
    /// directory): `*` stays within a directory, `**` crosses them, and a
    /// pattern without a slash matches at any depth. `!` negation is not
    /// supported.
    pub pattern: String,
    /// Custom line limit for matched files. An alias for `file.lines`; setting
    /// both is an error.
    #[serde(default)]
    pub limit: Option<u64>,
    /// Byte cap for matched files, checked beside the line limit. An alias for
    /// `file.bytes`; setting both is an error.
    #[serde(default)]
    pub max_bytes: Option<u64>,
    /// Cap on the whole file. A field it leaves unset keeps the language's
    /// `file` cap.
    #[serde(default)]
    pub file: Option<Cap>,
    /// Cap on one comment block.
    #[serde(default)]
    pub comment: Option<Cap>,
    /// Cap on comment lines in the whole file. Lines only in v1.
    #[serde(default)]
    pub comments: Option<Cap>,
    /// If true, matched files are excluded from checking.
    #[serde(default)]
    pub exclude: bool,
}

impl Override {
    /// The `file` cap with the scalar aliases folded in.
    #[must_use]
    pub fn file_cap(&self) -> Cap {
        let aliases = Cap::new(self.limit, self.max_bytes);
        self.file.unwrap_or_default().overlay(aliases)
    }

    /// Whether the override caps any scope, excluding `exclude` alone.
    #[must_use]
    pub fn has_any_cap(&self) -> bool {
        !self.file_cap().is_empty()
            || self.comment.is_some_and(|cap| !cap.is_empty())
            || self.comments.is_some_and(|cap| !cap.is_empty())
    }
}

/// Returns the default set of directories to exclude from scanning.
fn default_exclude_dirs() -> Vec<String> {
    vec!["target".to_owned()]
}

/// Top-level configuration for linecop.
#[derive(Debug, Clone, Deserialize, Serialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Config {
    /// The directory this config describes, as a path from the config file's
    /// directory (default: that directory). Override patterns resolve from
    /// it, and linecop scans it when no path is given. A config kept in
    /// `.config/` sets `root: ..`.
    #[serde(default)]
    pub root: Option<PathBuf>,
    /// What to count: "total" (default), "code", "code-comments".
    #[serde(default)]
    pub count_mode: CountMode,
    /// Per-language caps. Keys are tokei language names (e.g. "Rust", "Python").
    /// A scalar is the `file` line cap; a map names `file`, `comment` and
    /// `comments`.
    #[schemars(schema_with = "crate::schema::language_limits_schema")]
    pub limits: BTreeMap<String, ScopeCaps>,
    /// Scope definitions. The built-in `comment` and `comments` scopes exist
    /// without this key; an entry customizes one.
    #[serde(default)]
    pub scopes: BTreeMap<String, Scope>,
    /// Per-path overrides applied in order.
    #[serde(default)]
    pub overrides: Vec<Override>,
    /// Directory names to exclude from scanning (default: ["target"]).
    #[serde(default = "default_exclude_dirs")]
    pub exclude_dirs: Vec<String>,
    /// Scan dot-prefixed files and directories such as `.just/scripts`
    /// (default: false). VCS metadata directories stay excluded, and
    /// gitignored paths are still skipped.
    #[serde(default)]
    pub include_hidden: bool,
    /// Fallback limit for languages not listed in `limits`.
    /// Used when running without a config file.
    #[serde(default)]
    #[schemars(skip)]
    pub default_limit: Option<u64>,
    /// The resolved `root`, canonical: the directory override patterns are
    /// relative to. `None` matches them against paths as scanned.
    #[serde(skip)]
    #[schemars(skip)]
    pub base_dir: Option<PathBuf>,
}

impl Config {
    /// Creates a sensible default config (no per-language limits, 500-line
    /// default for every file).
    #[must_use]
    pub fn fallback() -> Self {
        Self {
            root: None,
            count_mode: CountMode::default(),
            limits: BTreeMap::new(),
            scopes: BTreeMap::new(),
            overrides: Vec::new(),
            exclude_dirs: default_exclude_dirs(),
            include_hidden: false,
            default_limit: Some(DEFAULT_LIMIT),
            base_dir: None,
        }
    }

    /// The file cap a language starts from. `default_limit` fills in only when
    /// `limits` has no key for the language: a key that sets another scope
    /// does not inherit the fallback file cap.
    #[must_use]
    pub fn base_file_cap(&self, language: &str) -> Cap {
        match self.limits.get(language) {
            Some(caps) => caps.file.unwrap_or_default(),
            None => Cap::new(self.default_limit, None),
        }
    }
}

/// Loads and validates a config from the given YAML file.
///
/// # Errors
///
/// Returns an error if the file cannot be read, parsed, or contains invalid
/// language names, scope caps or override rules, or if its `root` is no
/// directory.
pub fn load(path: &Path) -> Result<Config> {
    let contents = std::fs::read_to_string(path)
        .with_context(|| format!("failed to read config file: {}", path.display()))?;
    let mut config: Config = serde_yml::from_str(&contents)
        .with_context(|| format!("failed to parse config file: {}", path.display()))?;
    validate(&config)?;
    config.limits = canonical_limits(&config.limits)?;
    let canonical = path
        .canonicalize()
        .with_context(|| format!("failed to resolve config file: {}", path.display()))?;
    let config_dir = canonical.parent().map(Path::to_path_buf);
    config.base_dir = match (&config.root, config_dir) {
        (Some(root), Some(dir)) => Some(
            dir.join(root)
                .canonicalize()
                .ok()
                .filter(|resolved| resolved.is_dir())
                .with_context(|| format!("root {root:?} in {} is no directory", path.display()))?,
        ),
        (_, config_dir) => config_dir,
    };
    Ok(config)
}

/// Validates the language names, scope caps and override rules.
///
/// # Errors
///
/// Returns an error for an unknown language or scope, an empty cap, a byte cap
/// on a per-file comment scope, a per-file comment cap on a literate language,
/// an unknown override scope, a `gap` on a per-file scope, an alias that
/// conflicts with its `file` field, or an override that sets no cap and no
/// `exclude`.
pub fn validate(config: &Config) -> Result<()> {
    validate_limits(config)?;
    validate_scopes(config)?;
    validate_overrides(config)
}

fn validate_limits(config: &Config) -> Result<()> {
    for (key, caps) in &config.limits {
        let Ok(language) = key.parse::<LanguageType>() else {
            bail!("unknown language in limits: {key:?}");
        };
        let location = format!("limits.{key}");
        validate_caps(config, caps, &location)?;
        let entries = [
            ("file", &caps.file),
            ("comment", &caps.comment),
            ("comments", &caps.comments),
        ];
        for (scope, cap) in entries {
            if cap.is_none() || !language.is_literate() {
                continue;
            }
            if scope_per(config, scope) == Some(Per::File) {
                bail!(
                    "{location}: `{scope}` measures comment lines per file, \
                     which is not supported for the literate language {key:?}; \
                     tokei counts its prose as comments"
                );
            }
        }
        if caps.comment.is_some() {
            crate::comment::require(language.name(), &format!("{location}.comment"))?;
        }
    }
    Ok(())
}

fn validate_scopes(config: &Config) -> Result<()> {
    for (name, over) in &config.scopes {
        let Some(scope) = config.scope(name) else {
            bail!(
                "unknown scope in `scopes`: {name:?}; the built-ins are \
                 `comment` and `comments`"
            );
        };
        if scope.per == Per::File && over.gap.is_some() {
            bail!(
                "scope {name:?}: `gap` applies only to block scopes, but it \
                 measures per file"
            );
        }
    }
    Ok(())
}

fn validate_overrides(config: &Config) -> Result<()> {
    for (idx, ovr) in config.overrides.iter().enumerate() {
        let location = format!("override #{} (pattern {:?})", idx + 1, ovr.pattern);
        if ovr.limit.is_some() && ovr.file.and_then(|cap| cap.lines).is_some() {
            bail!("{location}: `limit` is an alias for `file.lines`, so set only one");
        }
        if ovr.max_bytes.is_some() && ovr.file.and_then(|cap| cap.bytes).is_some() {
            bail!("{location}: `max_bytes` is an alias for `file.bytes`, so set only one");
        }
        let caps = [
            ("file", &ovr.file),
            ("comment", &ovr.comment),
            ("comments", &ovr.comments),
        ];
        for (scope, cap) in caps {
            if let Some(cap) = cap {
                validate_cap(config, scope, *cap, &location)?;
            }
        }
        if !ovr.has_any_cap() && !ovr.exclude {
            bail!("{location} must set a cap or `exclude: true`");
        }
        compile_pattern(&ovr.pattern).with_context(|| format!("invalid pattern in {location}"))?;
    }
    Ok(())
}

fn validate_caps(config: &Config, caps: &ScopeCaps, location: &str) -> Result<()> {
    if caps.is_empty() {
        bail!("{location} sets no scope cap; use `file`, `comment` or `comments`");
    }
    let caps = [
        ("file", &caps.file),
        ("comment", &caps.comment),
        ("comments", &caps.comments),
    ];
    for (scope, cap) in caps {
        if let Some(cap) = cap {
            validate_cap(config, scope, *cap, location)?;
        }
    }
    Ok(())
}

/// The effective `per` of a caps key. `file` is not a configurable scope and
/// returns `None`; `comment` and `comments` resolve through `scopes`.
fn scope_per(config: &Config, scope: &str) -> Option<Per> {
    match scope {
        "file" => None,
        name => config.scope(name).map(|resolved| resolved.per),
    }
}

fn validate_cap(config: &Config, scope: &str, cap: Cap, location: &str) -> Result<()> {
    if cap.is_empty() {
        bail!("{location}: `{scope}` sets neither `lines` nor `bytes`");
    }
    if cap.bytes.is_some() && scope_per(config, scope) == Some(Per::File) {
        bail!(
            "{location}: `{scope}` measures per file and takes lines only in \
             v1, so `bytes` is not supported"
        );
    }
    Ok(())
}

/// Rekeys `limits` by tokei's display name, the name a counted file carries,
/// so a key holds its language under any spelling tokei parses: `Bash`,
/// `bash` and `BASH` all cap the files tokei calls `BASH`.
///
/// # Errors
///
/// Returns an error for a key tokei does not know, or for two keys that
/// name one language.
pub fn canonical_limits(
    limits: &BTreeMap<String, ScopeCaps>,
) -> Result<BTreeMap<String, ScopeCaps>> {
    let mut canonical = BTreeMap::new();
    for (key, caps) in limits {
        let Ok(language) = key.parse::<LanguageType>() else {
            bail!("unknown language in limits: {key:?}");
        };
        if canonical
            .insert(language.name().to_owned(), caps.clone())
            .is_some()
        {
            bail!("limits name {} twice, once as {key:?}", language.name());
        }
    }
    Ok(canonical)
}

/// Compiles an override pattern as one `.gitignore` line, matched against
/// paths relative to the config's `root`. A leading `./` anchors it
/// there, as a leading `/` does.
///
/// # Errors
///
/// Returns an error for a pattern gitignore rejects, a `!` negation (overrides
/// apply first-match, so order them instead), or a line that is no pattern.
pub fn compile_pattern(pattern: &str) -> Result<Gitignore> {
    if pattern.starts_with('!') {
        bail!("`!` negation is not supported; the first matching override wins");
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

use std::path::{Path, PathBuf};

use anyhow::{Result, bail};
use ignore::gitignore::Gitignore;
use tokei::LanguageType;

use crate::config::{Cap, Config, CountMode, Per, compile_pattern};
use crate::counter::FileStats;

/// A measured count held against its cap.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Gauge {
    /// The measured count (lines per the count mode, or bytes).
    pub count: u64,
    /// The configured cap.
    pub limit: u64,
    /// The effective threshold after applying the baseline percentage.
    pub baseline_limit: u64,
    /// Whether the count reaches the reporting threshold.
    pub breached: bool,
}

impl Gauge {
    /// At a baseline of 100 the count breaches only when it strictly exceeds
    /// the cap; below 100 it breaches at or above the threshold.
    fn new(count: u64, limit: u64, baseline: u8) -> Self {
        let baseline_limit = limit * u64::from(baseline) / 100;
        let breached = if baseline == 100 {
            count > limit
        } else {
            count >= baseline_limit
        };
        Self {
            count,
            limit,
            baseline_limit,
            breached,
        }
    }
}

/// A scope's measured count against its cap, with the scope's message.
#[derive(Debug, Clone)]
pub struct ScopeGauge {
    /// The scope's name, e.g. `comments`.
    pub scope: String,
    /// The message reported when the scope breaches.
    pub message: String,
    /// The measured count and its cap.
    pub gauge: Gauge,
}

/// A file that breaches its line limit, its byte cap, or a scope cap.
#[derive(Debug, Clone)]
pub struct Violation {
    /// Path to the offending file.
    pub path: PathBuf,
    /// Language of the file.
    pub language: String,
    /// Line count against the line limit; `None` when no line limit applies.
    pub lines: Option<Gauge>,
    /// Byte count against `max_bytes`; `None` when no override sets one.
    pub bytes: Option<Gauge>,
    /// Per-scope gauges; empty when no scope cap applies to the file.
    pub scopes: Vec<ScopeGauge>,
}

/// A compiled override rule ready for matching.
struct CompiledOverride {
    matcher: Gitignore,
    file: Cap,
    comments: Option<Cap>,
    exclude: bool,
}

impl CompiledOverride {
    fn compile_all(config: &Config) -> Vec<Self> {
        config
            .overrides
            .iter()
            .filter_map(|ovr| {
                compile_pattern(&ovr.pattern).ok().map(|matcher| Self {
                    matcher,
                    file: ovr.file_cap(),
                    comments: ovr.comments,
                    exclude: ovr.exclude,
                })
            })
            .collect()
    }

    fn matches(&self, path: &Path) -> bool {
        self.matcher
            .matched_path_or_any_parents(path, false)
            .is_ignore()
    }
}

/// The caps a file is held to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Caps {
    lines: Option<u64>,
    bytes: Option<u64>,
    comments: Option<Cap>,
}

/// Selects the line count based on the configured count mode.
fn select_count(file: &FileStats, mode: CountMode) -> u64 {
    match mode {
        CountMode::Total => file.total,
        CountMode::Code => file.code,
        CountMode::CodeComments => file.code + file.comments,
    }
}

/// The path override patterns see: relative to the config's `root`.
/// `None` for a file outside it, which no override reaches, as a
/// `.gitignore` never reaches outside its own directory. Without a config
/// file, the path as scanned.
fn match_path(path: &Path, base: Option<&Path>) -> Option<PathBuf> {
    let Some(base) = base else {
        return path.is_relative().then(|| path.to_path_buf());
    };
    let canonical = path.canonicalize().ok()?;
    canonical.strip_prefix(base).ok().map(Path::to_path_buf)
}

/// Finds the caps for a file, or `None` when it is excluded. The first
/// matching override wins; a cap it leaves unset falls back to the language's
/// cap for that scope.
fn effective_caps(
    file: &FileStats,
    config: &Config,
    compiled: &[CompiledOverride],
) -> Option<Caps> {
    let base = config.base_file_cap(&file.language);
    let language_comments = config
        .limits
        .get(&file.language)
        .and_then(|caps| caps.comments);
    let path = match_path(&file.path, config.base_dir.as_deref());
    let matched = path.and_then(|path| compiled.iter().find(|ovr| ovr.matches(&path)));
    match matched {
        Some(ovr) if ovr.exclude => None,
        Some(ovr) => {
            let file = ovr.file.overlay(base);
            Some(Caps {
                lines: file.lines,
                bytes: file.bytes,
                comments: ovr.comments.or(language_comments),
            })
        }
        None => Some(Caps {
            lines: base.lines,
            bytes: base.bytes,
            comments: language_comments,
        }),
    }
}

/// Checks all files against their caps and returns violations.
///
/// `baseline` is a percentage (1-100) applied to line limits, byte caps and
/// scope caps alike. At 100, a file is reported only when it strictly exceeds
/// a cap (backward-compatible default). Below 100, files at or above
/// `baseline` percent of a cap are reported.
///
/// Glob patterns from overrides are compiled once upfront for efficiency.
/// Invalid patterns are skipped (they are validated at config load time).
///
/// # Errors
///
/// Returns an error when an effective `comments` cap reaches a literate
/// language, whose prose tokei counts as comments.
pub fn check(files: &[FileStats], config: &Config, baseline: u8) -> Result<Vec<Violation>> {
    let compiled = CompiledOverride::compile_all(config);

    let mut violations = Vec::new();
    for file in files {
        let Some(caps) = effective_caps(file, config, &compiled) else {
            continue;
        };
        let lines = caps
            .lines
            .map(|limit| Gauge::new(select_count(file, config.count_mode), limit, baseline));
        let bytes = caps
            .bytes
            .map(|limit| Gauge::new(file.bytes, limit, baseline));
        let scopes = comment_gauges(file, caps.comments, config, baseline)?;
        if lines.iter().chain(&bytes).any(|gauge| gauge.breached)
            || scopes.iter().any(|scope| scope.gauge.breached)
        {
            violations.push(Violation {
                path: file.path.clone(),
                language: file.language.clone(),
                lines,
                bytes,
                scopes,
            });
        }
    }
    Ok(violations)
}

/// Gauges the `comments` scope from tokei's comment-line count.
///
/// A `comments` cap that resolves to a block scope is rejected: this version
/// has no block extractor, so silently ignoring it would let the config claim
/// a cap the checker never applies.
///
/// A literate language is rejected before measuring: tokei counts its prose
/// as comments, so a total comment cap there would be a line count in
/// disguise.
fn comment_gauges(
    file: &FileStats,
    cap: Option<Cap>,
    config: &Config,
    baseline: u8,
) -> Result<Vec<ScopeGauge>> {
    let Some(cap) = cap.filter(|cap| !cap.is_empty()) else {
        return Ok(Vec::new());
    };
    let Some(scope) = config.scope("comments") else {
        return Ok(Vec::new());
    };
    if scope.per != Per::File {
        bail!(
            "{}: the `comments` scope resolves to `per: block` for the {:?} \
             language, but this version enforces only per-file comment caps; \
             use the `comment` scope for blocks",
            file.path.display(),
            file.language,
        );
    }
    if is_literate(&file.language) {
        bail!(
            "{}: `comments` measures comment lines per file, which is not \
             supported for the literate language {:?}; tokei counts its prose \
             as comments",
            file.path.display(),
            file.language,
        );
    }
    let Some(limit) = cap.lines else {
        bail!(
            "{}: `comments` takes lines only when it measures per file, but \
             the cap on the {:?} language sets only bytes",
            file.path.display(),
            file.language,
        );
    };
    Ok(vec![ScopeGauge {
        scope: "comments".to_owned(),
        message: scope.message,
        gauge: Gauge::new(file.comments, limit, baseline),
    }])
}

/// Whether tokei treats a language as literate: prose rather than code, so
/// its comment count is not a comment-line count.
fn is_literate(language: &str) -> bool {
    language
        .parse::<LanguageType>()
        .is_ok_and(LanguageType::is_literate)
}

#[cfg(test)]
mod comments_tests;
#[cfg(test)]
mod tests;

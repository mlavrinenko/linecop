use std::path::{Path, PathBuf};

use ignore::gitignore::Gitignore;

use crate::config::{Cap, Config, CountMode, compile_pattern};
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

/// A file that breaches its line limit, its byte cap, or both.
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
}

/// A compiled override rule ready for matching.
struct CompiledOverride {
    matcher: Gitignore,
    file: Cap,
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
/// matching override wins; a `file` field it leaves unset falls back to the
/// language's `file` cap.
fn effective_caps(
    file: &FileStats,
    config: &Config,
    compiled: &[CompiledOverride],
) -> Option<Caps> {
    let language = config.base_file_cap(&file.language);
    let path = match_path(&file.path, config.base_dir.as_deref());
    let matched = path.and_then(|path| compiled.iter().find(|ovr| ovr.matches(&path)));
    match matched {
        Some(ovr) if ovr.exclude => None,
        Some(ovr) => {
            let caps = ovr.file.overlay(language);
            Some(Caps {
                lines: caps.lines,
                bytes: caps.bytes,
            })
        }
        None => Some(Caps {
            lines: language.lines,
            bytes: language.bytes,
        }),
    }
}

/// Checks all files against their caps and returns violations.
///
/// `baseline` is a percentage (1-100) applied to line limits and byte caps
/// alike. At 100, a file is reported only when it strictly exceeds a cap
/// (backward-compatible default). Below 100, files at or above `baseline`
/// percent of a cap are reported.
///
/// Glob patterns from overrides are compiled once upfront for efficiency.
/// Invalid patterns are skipped (they are validated at config load time).
pub fn check(files: &[FileStats], config: &Config, baseline: u8) -> Vec<Violation> {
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
        if lines.iter().chain(&bytes).any(|gauge| gauge.breached) {
            violations.push(Violation {
                path: file.path.clone(),
                language: file.language.clone(),
                lines,
                bytes,
            });
        }
    }
    violations
}

#[cfg(test)]
mod tests;

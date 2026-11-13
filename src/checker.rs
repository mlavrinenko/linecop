use std::path::PathBuf;

use anyhow::Result;

use crate::config::{Config, CountMode};
use crate::counter::FileStats;

#[cfg(test)]
mod blocks_tests;
mod caps;
mod comment_blocks;
mod comments;
#[cfg(test)]
mod comments_tests;
#[cfg(test)]
mod tests;

use caps::{CompiledOverride, effective_caps};
use comment_blocks::block_gauges;
use comments::comment_gauges;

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

/// A scope's measurement against its cap, with the scope's message.
///
/// A per-file gauge has no range. A block gauge carries the block's first and
/// last line and either or both of a line and a byte measurement.
#[derive(Debug, Clone)]
pub struct ScopeGauge {
    /// The scope's name, e.g. `comment`.
    pub scope: String,
    /// The message reported when the scope breaches.
    pub message: String,
    /// First line of the block, 1-based; `None` for a per-file gauge.
    pub start: Option<u64>,
    /// Last line of the block, 1-based; `None` for a per-file gauge.
    pub end: Option<u64>,
    /// Line count against the scope's line cap; `None` when it sets none.
    pub lines: Option<Gauge>,
    /// Byte count against the scope's byte cap; `None` when it sets none.
    pub bytes: Option<Gauge>,
}

impl ScopeGauge {
    /// Whether either measured count reaches its reporting threshold.
    fn breached(&self) -> bool {
        self.lines
            .iter()
            .chain(&self.bytes)
            .any(|gauge| gauge.breached)
    }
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
    /// Per-scope gauges, breaching scopes only; empty when no scope cap
    /// applies to the file or none breaches.
    pub scopes: Vec<ScopeGauge>,
}

/// Selects the line count based on the configured count mode.
fn select_count(file: &FileStats, mode: CountMode) -> u64 {
    match mode {
        CountMode::Total => file.total,
        CountMode::Code => file.code,
        CountMode::CodeComments => file.code + file.comments,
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
/// language, whose prose tokei counts as comments, or when an effective
/// `comment` cap reaches a language outside the comment-cap table.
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
        let mut scopes = comment_gauges(file, caps.comments, config, baseline)?;
        scopes.extend(block_gauges(file, caps.comment, config, baseline)?);
        if lines.iter().chain(&bytes).any(|gauge| gauge.breached)
            || scopes.iter().any(ScopeGauge::breached)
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

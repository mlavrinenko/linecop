use std::path::PathBuf;

use anyhow::Result;

use crate::config::{Count, Resolution, Resolver};
use crate::counter::FileStats;

mod comment_blocks;
mod comments;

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
    /// The scope's name, e.g. `comment-block`.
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
    /// Byte count against the byte cap; `None` when no byte cap applies.
    pub bytes: Option<Gauge>,
    /// Per-scope gauges, breaching scopes only; empty when no scope cap
    /// applies to the file or none breaches.
    pub scopes: Vec<ScopeGauge>,
}

/// Selects the line count based on the configured count mode.
fn select_count(file: &FileStats, count: Count) -> u64 {
    match count {
        Count::Total => file.total,
        Count::Code => file.code,
        Count::CodeComments => file.code + file.comments,
    }
}

/// Checks all files against their resolved caps, with `baseline` scaling every cap.
/// # Errors
/// Fails when a cap reaches a language its scope cannot measure.
pub fn check(files: &[FileStats], resolver: &Resolver<'_>, baseline: u8) -> Result<Vec<Violation>> {
    let count = resolver.count();
    let mut violations = Vec::new();
    for file in files {
        let Resolution::Capped(caps) = resolver.resolve(&file.path, &file.language) else {
            continue;
        };
        let file_cap = caps.cap("file");
        let lines = file_cap
            .and_then(|cap| cap.lines)
            .map(|limit| Gauge::new(select_count(file, count), limit, baseline));
        let bytes = file_cap
            .and_then(|cap| cap.bytes)
            .map(|limit| Gauge::new(file.bytes, limit, baseline));
        let mut scopes = comment_gauges(file, &caps, baseline)?;
        scopes.extend(block_gauges(file, &caps, baseline)?);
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

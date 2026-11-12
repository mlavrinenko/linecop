//! The `comment` scope: one gauge per comment block, with its line range.

use anyhow::{Context as _, Result};

use crate::comment::extract;
use crate::config::{Cap, Config, Gap, Per, ResolvedScope};
use crate::counter::FileStats;

use super::{Gauge, ScopeGauge};

/// Gauges every comment block in `file` against its effective `comment` cap.
///
/// A block is reported when either its line count or its byte count reaches
/// the configured cap. A scope moved to `per: file` aggregates the blocks
/// into one gauge with no range.
pub(super) fn block_gauges(
    file: &FileStats,
    cap: Option<Cap>,
    config: &Config,
    baseline: u8,
) -> Result<Vec<ScopeGauge>> {
    let Some(cap) = cap.filter(|cap| !cap.is_empty()) else {
        return Ok(Vec::new());
    };
    let Some(scope) = config.scope("comment") else {
        return Ok(Vec::new());
    };
    let gap = scope.gap.unwrap_or(Gap::Any);
    let blocks = extract(&file.path, &file.language, gap).with_context(|| {
        format!(
            "{}: the `comment` cap cannot be checked",
            file.path.display()
        )
    })?;

    let mut gauges = Vec::new();
    if scope.per == Per::File {
        // Config validation rejects a byte cap on a per-file scope, so the
        // aggregate measures lines only.
        let Some(limit) = cap.lines else {
            return Ok(gauges);
        };
        let lines = blocks.iter().map(|block| block.lines).sum();
        push(
            &mut gauges,
            &scope,
            Cap::lines(limit),
            baseline,
            (lines, 0, None, None),
        );
        return Ok(gauges);
    }
    for block in blocks {
        push(
            &mut gauges,
            &scope,
            cap,
            baseline,
            (block.lines, block.bytes, Some(block.start), Some(block.end)),
        );
    }
    Ok(gauges)
}

/// Pushes one gauge when either metric reaches its threshold.
fn push(
    gauges: &mut Vec<ScopeGauge>,
    scope: &ResolvedScope,
    cap: Cap,
    baseline: u8,
    (count_lines, count_bytes, start, end): (u64, u64, Option<u64>, Option<u64>),
) {
    let lines = cap
        .lines
        .map(|limit| Gauge::new(count_lines, limit, baseline));
    let bytes = cap
        .bytes
        .map(|limit| Gauge::new(count_bytes, limit, baseline));
    if !lines.iter().chain(&bytes).any(|gauge| gauge.breached) {
        return;
    }
    gauges.push(ScopeGauge {
        scope: "comment".to_owned(),
        message: scope.message.clone(),
        start,
        end,
        lines,
        bytes,
    });
}

//! The `comment-block` scope: one gauge per comment block, with its line range.

use anyhow::{Context as _, Result};

use crate::comment::extract;
use crate::config::{Cap, EffectiveCaps, Gap};
use crate::counter::FileStats;

use super::{Gauge, ScopeGauge};

/// Gauges every comment block against its effective `comment-block` cap.
///
/// Reports a block when either metric reaches the cap.
pub(super) fn block_gauges(
    file: &FileStats,
    caps: &EffectiveCaps,
    baseline: u8,
) -> Result<Vec<ScopeGauge>> {
    let Some(effective) = caps.get("comment-block") else {
        return Ok(Vec::new());
    };
    let Some(cap) = effective.cap().filter(|cap| !cap.is_empty()) else {
        return Ok(Vec::new());
    };
    let Some(scope) = effective.scope.as_ref() else {
        return Ok(Vec::new());
    };
    let gap = scope.gap.unwrap_or(Gap::Any);
    let blocks = extract(&file.path, &file.language, gap).with_context(|| {
        format!(
            "{}: the `comment-block` cap cannot be checked",
            file.path.display()
        )
    })?;

    let mut gauges = Vec::new();
    let message = effective.message().unwrap_or_default();
    for block in blocks {
        push(
            &mut gauges,
            message,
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
    message: &str,
    cap: &Cap,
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
        scope: "comment-block".to_owned(),
        message: message.to_owned(),
        start,
        end,
        lines,
        bytes,
    });
}

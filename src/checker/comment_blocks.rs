//! The `comment-block` select: one gauge per comment block, with its range.

use anyhow::{Context as _, Result};

use crate::comment::extract;
use crate::config::{EffectiveCap, Gap};
use crate::counter::FileStats;

use super::{Gauge, ScopeGauge};

/// Gauges every block against one measure, near and ok included; the report
/// filters. `contains` filters nodes before gap merging.
pub(super) fn block_gauges(
    file: &FileStats,
    measure: &str,
    effective: &EffectiveCap,
    baseline: u8,
    gauges: &mut Vec<ScopeGauge>,
) -> Result<()> {
    let Some(cap) = effective.cap().filter(|cap| !cap.is_empty()) else {
        return Ok(());
    };
    let Some(scope) = effective.scope.as_ref() else {
        return Ok(());
    };
    let message = effective.message().unwrap_or_default();
    let blocks = extract(
        &file.path,
        &file.language,
        measure,
        scope.gap.unwrap_or(Gap::Any),
        scope.contains.as_deref(),
    )
    .with_context(|| {
        format!(
            "{}: the `{measure}` cap cannot be checked",
            file.path.display()
        )
    })?;
    for block in blocks {
        let lines = cap
            .lines
            .map(|limit| Gauge::new(block.lines, limit, baseline));
        let bytes = cap
            .bytes
            .map(|limit| Gauge::new(block.bytes, limit, baseline));
        gauges.push(ScopeGauge {
            scope: measure.to_owned(),
            message: message.to_owned(),
            start: Some(block.start),
            end: Some(block.end),
            lines,
            bytes,
        });
    }
    Ok(())
}

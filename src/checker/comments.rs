//! The `comment-lines` select: one per-file gauge from tokei's comment count,
//! or from the comment nodes matching a scope's `contains`.

use anyhow::{Context as _, Result, bail};
use tokei::LanguageType;

use crate::comment::extract;
use crate::config::{EffectiveCap, Gap};
use crate::counter::FileStats;

use super::{Gauge, ScopeGauge};

/// Gauges the per-file count for one measure, near and ok included; the report
/// filters. `contains` narrows it to matching comment nodes, and a literate
/// language is rejected because tokei counts its prose as comments.
pub(super) fn comment_gauges(
    file: &FileStats,
    measure: &str,
    effective: &EffectiveCap,
    baseline: u8,
    gauges: &mut Vec<ScopeGauge>,
) -> Result<()> {
    let Some(cap) = effective.cap().filter(|cap| !cap.is_empty()) else {
        return Ok(());
    };
    if is_literate(&file.language) {
        bail!(
            "{}: `{measure}` measures comment lines per file, which is not \
             supported for the literate language {:?}; tokei counts its prose \
             as comments",
            file.path.display(),
            file.language,
        );
    }
    let Some(limit) = cap.lines else {
        bail!(
            "{}: `{measure}` takes lines only, but the cap on the {:?} file \
             sets only bytes",
            file.path.display(),
            file.language,
        );
    };
    let count = match effective
        .scope
        .as_ref()
        .and_then(|scope| scope.contains.as_deref())
    {
        Some(contains) => matching_lines(file, measure, contains)?,
        None => file.comments,
    };
    gauges.push(ScopeGauge {
        scope: measure.to_owned(),
        message: effective.message().unwrap_or_default().to_owned(),
        start: None,
        end: None,
        lines: Some(Gauge::new(count, limit, baseline)),
        bytes: None,
    });
    Ok(())
}

/// Counts the comment lines in nodes holding `contains`, across the file.
fn matching_lines(file: &FileStats, measure: &str, contains: &str) -> Result<u64> {
    let blocks = extract(
        &file.path,
        &file.language,
        measure,
        Gap::Any,
        Some(contains),
    )
    .with_context(|| {
        format!(
            "{}: the `{measure}` cap cannot be checked",
            file.path.display()
        )
    })?;
    Ok(blocks.iter().map(|block| block.lines).sum())
}

/// Whether tokei treats a language as literate: prose rather than code, so
/// its comment count is not a comment-line count.
fn is_literate(language: &str) -> bool {
    language
        .parse::<LanguageType>()
        .is_ok_and(LanguageType::is_literate)
}

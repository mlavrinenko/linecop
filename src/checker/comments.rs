//! The `comment-lines` select: one per-file gauge from tokei's comment count.

use anyhow::{Result, bail};
use tokei::LanguageType;

use crate::config::EffectiveCap;
use crate::counter::FileStats;

use super::{Gauge, ScopeGauge};

/// Gauges the per-file comment-line count for one effective measure.
///
/// Every capped file gets a gauge, near and ok included; the report filters.
/// A literate language is rejected, as its prose is what tokei counts.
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
    gauges.push(ScopeGauge {
        scope: measure.to_owned(),
        message: effective.message().unwrap_or_default().to_owned(),
        start: None,
        end: None,
        lines: Some(Gauge::new(file.comments, limit, baseline)),
        bytes: None,
    });
    Ok(())
}

/// Whether tokei treats a language as literate: prose rather than code, so
/// its comment count is not a comment-line count.
fn is_literate(language: &str) -> bool {
    language
        .parse::<LanguageType>()
        .is_ok_and(LanguageType::is_literate)
}

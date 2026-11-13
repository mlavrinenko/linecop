//! The per-file `comment-lines` scope, measured from tokei's comment count.

use anyhow::{Result, bail};
use tokei::LanguageType;

use crate::config::EffectiveCaps;
use crate::counter::FileStats;

use super::{Gauge, ScopeGauge};

/// Gauges the per-file `comment-lines` cap from tokei's comment-line count.
///
/// Only breaches are returned. A literate language is rejected, as its prose
/// is what tokei counts as comments.
pub(super) fn comment_gauges(
    file: &FileStats,
    caps: &EffectiveCaps,
    baseline: u8,
) -> Result<Vec<ScopeGauge>> {
    let Some(effective) = caps.get("comment-lines") else {
        return Ok(Vec::new());
    };
    let Some(cap) = effective.cap().filter(|cap| !cap.is_empty()) else {
        return Ok(Vec::new());
    };
    if is_literate(&file.language) {
        bail!(
            "{}: `comment-lines` measures comment lines per file, which is \
             not supported for the literate language {:?}; tokei counts its \
             prose as comments",
            file.path.display(),
            file.language,
        );
    }
    let Some(limit) = cap.lines else {
        bail!(
            "{}: `comment-lines` takes lines only, but the cap on the {:?} \
             file sets only bytes",
            file.path.display(),
            file.language,
        );
    };
    let gauge = Gauge::new(file.comments, limit, baseline);
    if !gauge.breached {
        return Ok(Vec::new());
    }
    Ok(vec![ScopeGauge {
        scope: "comment-lines".to_owned(),
        message: effective.message().unwrap_or_default().to_owned(),
        start: None,
        end: None,
        lines: Some(gauge),
        bytes: None,
    }])
}

/// Whether tokei treats a language as literate: prose rather than code, so
/// its comment count is not a comment-line count.
fn is_literate(language: &str) -> bool {
    language
        .parse::<LanguageType>()
        .is_ok_and(LanguageType::is_literate)
}

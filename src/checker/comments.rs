//! The per-file `comments` scope, measured from tokei's comment-line count.

use anyhow::{Result, bail};
use tokei::LanguageType;

use crate::config::{Cap, Config, Per};
use crate::counter::FileStats;

use super::{Gauge, ScopeGauge};

/// Gauges the per-file `comments` cap from tokei's comment-line count.
///
/// Only breaches are returned. A cap resolving to a block scope is rejected,
/// as is a literate language, whose prose tokei counts as comments.
pub(super) fn comment_gauges(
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
            "{}: the `comments` scope measures comment lines per file, but \
             it resolves to `per: block` for the {:?} language; the \
             `comment` scope measures blocks",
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
    let gauge = Gauge::new(file.comments, limit, baseline);
    if !gauge.breached {
        return Ok(Vec::new());
    }
    Ok(vec![ScopeGauge {
        scope: "comments".to_owned(),
        message: scope.message,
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

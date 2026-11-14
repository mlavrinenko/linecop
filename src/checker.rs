//! Measures files against their resolved caps and carries every gauge.

use std::path::PathBuf;

use anyhow::{Context as _, Result};

use crate::comment::{self, CommentBlock};
use crate::config::{Cap, Count, EffectiveCaps, Gap, Resolution, Resolver, Select};
use crate::counter::FileStats;

mod comment_blocks;
mod comments;

#[cfg(test)]
mod blocks_tests;
#[cfg(test)]
mod comments_tests;
#[cfg(test)]
mod tests;

use comment_blocks::block_gauges;
use comments::comment_gauges;

/// One file's stats and, when the caller has it, its in-memory source.
struct FileInput<'a> {
    file: &'a FileStats,
    source: Option<&'a [u8]>,
}

/// A measured count held against its cap.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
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

/// A scope's measurement against its cap, with the scope's message. A per-file
/// gauge has no range; a block gauge carries the block's first and last line
/// and either or both of a line and a byte measurement.
#[derive(Debug, Clone)]
#[non_exhaustive]
pub struct ScopeGauge {
    /// The measure's name, e.g. `comment-block` or a custom scope.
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
    #[must_use]
    pub fn breached(&self) -> bool {
        self.lines
            .iter()
            .chain(&self.bytes)
            .any(|gauge| gauge.breached)
    }
}

/// Every gauge measured for one capped file.
#[derive(Debug, Clone)]
pub struct FileReport {
    /// Path to the checked file.
    pub path: PathBuf,
    /// Language of the file.
    pub language: String,
    /// The file cap's effective message; `None` when it sets none.
    pub message: Option<String>,
    /// Line count against the file line cap; `None` when it sets none.
    pub lines: Option<Gauge>,
    /// Byte count against the file byte cap; `None` when it sets none.
    pub bytes: Option<Gauge>,
    /// Every scope gauge, near and ok included.
    pub scopes: Vec<ScopeGauge>,
}

impl FileReport {
    /// Whether any gauge on the file reaches its reporting threshold.
    #[must_use]
    pub fn has_breaches(&self) -> bool {
        self.lines
            .iter()
            .chain(&self.bytes)
            .any(|gauge| gauge.breached)
            || self.scopes.iter().any(ScopeGauge::breached)
    }
}

/// Every capped file the check measured, with every gauge.
#[derive(Debug, Clone, Default)]
#[non_exhaustive]
pub struct CheckReport {
    /// One entry per file that has at least one effective gauge.
    pub files: Vec<FileReport>,
}

impl CheckReport {
    /// Whether any gauge reaches its reporting threshold.
    #[must_use]
    pub fn has_breaches(&self) -> bool {
        self.files.iter().any(FileReport::has_breaches)
    }
}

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
pub(crate) fn check(
    files: &[FileStats],
    resolver: &Resolver<'_>,
    baseline: u8,
) -> Result<CheckReport> {
    let count = resolver.count();
    let mut reports = Vec::new();
    for file in files {
        let resolution = resolver.resolve(&file.path, &file.language);
        if let Some(report) = check_file(file, resolution, None, count, baseline)? {
            reports.push(report);
        }
    }
    Ok(CheckReport { files: reports })
}

/// Checks one in-memory file; `source` replaces the file on disk.
///
/// # Errors
/// Fails when a comment cap needs text from non-UTF-8 bytes.
pub(crate) fn check_source(
    file: &FileStats,
    source: &[u8],
    resolver: &Resolver<'_>,
    baseline: u8,
) -> Result<CheckReport> {
    let count = resolver.count();
    let resolution = resolver.resolve_virtual(&file.path, &file.language);
    let files = check_file(file, resolution, Some(source), count, baseline)?
        .into_iter()
        .collect();
    Ok(CheckReport { files })
}

fn check_file(
    file: &FileStats,
    resolution: Resolution,
    source: Option<&[u8]>,
    count: Count,
    baseline: u8,
) -> Result<Option<FileReport>> {
    let Resolution::Capped(caps) = resolution else {
        return Ok(None);
    };
    let file_entry = caps.get("file");
    let file_cap = file_entry.and_then(|entry| entry.cap());
    let message = file_entry
        .and_then(|entry| entry.message())
        .map(str::to_owned);
    let lines = file_cap
        .and_then(|cap| cap.lines)
        .map(|limit| Gauge::new(select_count(file, count), limit, baseline));
    let bytes = file_cap
        .and_then(|cap| cap.bytes)
        .map(|limit| Gauge::new(file.bytes, limit, baseline));
    let input = FileInput { file, source };
    let scopes = scope_gauges(&input, &caps, baseline)?;
    if !has_cap(&caps) {
        return Ok(None);
    }
    Ok(Some(FileReport {
        path: file.path.clone(),
        language: file.language.clone(),
        message,
        lines,
        bytes,
        scopes,
    }))
}

/// Whether any measure leaves a cap in force.
fn has_cap(caps: &EffectiveCaps) -> bool {
    caps.iter()
        .any(|(_, entry)| entry.cap().is_some_and(|cap| !cap.is_empty()))
}

/// Measures every effective non-file cap by its resolved scope.
fn scope_gauges(
    input: &FileInput<'_>,
    caps: &EffectiveCaps,
    baseline: u8,
) -> Result<Vec<ScopeGauge>> {
    let mut gauges = Vec::new();
    for (name, effective) in caps.iter() {
        let Some(scope) = effective.scope.as_ref() else {
            continue;
        };
        if effective.cap().is_none_or(Cap::is_empty) {
            continue;
        }
        match scope.select {
            Select::CommentBlock => {
                block_gauges(input, name, effective, baseline, &mut gauges)?;
            }
            Select::CommentLines => {
                comment_gauges(input, name, effective, baseline, &mut gauges)?;
            }
        }
    }
    Ok(gauges)
}

/// Extracts comment blocks from `source`, else from the file at `file.path`.
/// A non-UTF-8 source fails only when a comment cap asks for text.
fn extract_blocks(
    input: &FileInput<'_>,
    measure: &str,
    gap: Gap,
    contains: Option<&str>,
) -> Result<Vec<CommentBlock>> {
    let FileInput { file, source } = input;
    let Some(bytes) = source else {
        return comment::extract(&file.path, &file.language, measure, gap, contains)
            .with_context(|| cannot_check(file, measure));
    };
    let text = std::str::from_utf8(bytes).with_context(|| {
        format!(
            "{}: the `{measure}` cap needs text, but the source is not UTF-8",
            file.path.display()
        )
    })?;
    let grammar =
        comment::require(&file.language, measure).with_context(|| cannot_check(file, measure))?;
    comment::extract_from_source(text, grammar, gap, contains)
        .with_context(|| cannot_check(file, measure))
}

fn cannot_check(file: &FileStats, measure: &str) -> String {
    format!(
        "{}: the `{measure}` cap cannot be checked",
        file.path.display()
    )
}

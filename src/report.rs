//! Renders a [`CheckReport`] as text, JSON or paths.

use std::cmp::Ordering;
use std::collections::{BTreeMap, BTreeSet};
use std::io::Write;

use anstyle::{AnsiColor, Style};
use anyhow::Result;
use serde::Serialize;

use crate::checker::{CheckReport, FileReport, Gauge, ScopeGauge};

const STYLE_BOLD: Style = Style::new().bold();
const STYLE_RED: Style = AnsiColor::Red.on_default().bold();
const STYLE_GREEN: Style = AnsiColor::Green.on_default().bold();
const STYLE_YELLOW: Style = AnsiColor::Yellow.on_default();

/// Output format for reports.
#[derive(Debug, Clone, Copy, Default, clap::ValueEnum)]
pub enum Format {
    /// Human-readable text output.
    #[default]
    Text,
    /// JSON array of breaching files.
    Json,
    /// Paths only, one per line (for piping to other tools).
    Paths,
}

#[derive(Serialize)]
struct JsonFileReport {
    path: String,
    language: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    message: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    lines: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    limit: Option<u64>,
    #[serde(rename = "baseline-limit", skip_serializing_if = "Option::is_none")]
    baseline_limit: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    bytes: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    max_bytes: Option<u64>,
    #[serde(rename = "baseline-max-bytes", skip_serializing_if = "Option::is_none")]
    baseline_max_bytes: Option<u64>,
    status: &'static str,
    scopes: Vec<JsonScopeGauge>,
}

#[derive(Serialize)]
struct JsonScopeGauge {
    scope: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    start: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    end: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    count: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    limit: Option<u64>,
    #[serde(rename = "baseline-limit", skip_serializing_if = "Option::is_none")]
    baseline_limit: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    bytes: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    max_bytes: Option<u64>,
    #[serde(rename = "baseline-max-bytes", skip_serializing_if = "Option::is_none")]
    baseline_max_bytes: Option<u64>,
    status: &'static str,
    message: String,
}

/// Prints breaching gauges, or the `top` closest files when given.
///
/// # Errors
/// Fails if writing to the output fails.
pub fn print(
    writer: &mut dyn Write,
    report: &CheckReport,
    format: Format,
    top: Option<usize>,
) -> Result<()> {
    match format {
        Format::Text => print_text(writer, report, top),
        Format::Json => print_json(writer, report, top),
        Format::Paths => print_paths(writer, report),
    }
}

/// A gauge's place against its cap and the baseline.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Status {
    Ok,
    Near,
    Over,
}

impl Status {
    fn of(gauge: Gauge) -> Self {
        if gauge.count > gauge.limit {
            Self::Over
        } else if gauge.count >= gauge.baseline_limit {
            Self::Near
        } else {
            Self::Ok
        }
    }

    fn as_str(self) -> &'static str {
        match self {
            Self::Ok => "ok",
            Self::Near => "near",
            Self::Over => "over",
        }
    }
}

/// A reported gauge with the words naming its unit and its cap.
#[derive(Clone, Copy)]
struct Breach<'a> {
    gauge: Gauge,
    status: Status,
    /// The measure's name, printed before the count for a scope gauge.
    scope: Option<&'a str>,
    unit: &'a str,
    cap: &'a str,
    /// The measure's message, printed after the numbers.
    message: Option<&'a str>,
    /// First and last line of a block gauge, 1-based and inclusive.
    range: Option<(u64, u64)>,
}

fn non_empty(text: &str) -> Option<&str> {
    Some(text).filter(|text| !text.is_empty())
}

fn file_gauges(file: &FileReport) -> impl Iterator<Item = Breach<'_>> {
    let message = file.message.as_deref().and_then(non_empty);
    let lines = file.lines.map(|gauge| Breach {
        gauge,
        status: Status::of(gauge),
        scope: None,
        unit: "lines",
        cap: "limit",
        message,
        range: None,
    });
    let bytes = file.bytes.map(|gauge| Breach {
        gauge,
        status: Status::of(gauge),
        scope: None,
        unit: "bytes",
        cap: "max_bytes",
        message,
        range: None,
    });
    lines.into_iter().chain(bytes)
}

fn scope_gauges(file: &FileReport) -> impl Iterator<Item = Breach<'_>> {
    file.scopes.iter().flat_map(|scope| {
        let range = scope.start.zip(scope.end);
        let message = non_empty(&scope.message);
        let lines = scope.lines.map(|gauge| Breach {
            gauge,
            status: Status::of(gauge),
            scope: Some(&scope.scope),
            unit: "lines",
            cap: "limit",
            message,
            range,
        });
        let bytes = scope.bytes.map(|gauge| Breach {
            gauge,
            status: Status::of(gauge),
            scope: Some(&scope.scope),
            unit: "bytes",
            cap: "max_bytes",
            message,
            range,
        });
        lines.into_iter().chain(bytes)
    })
}

fn rows(file: &FileReport) -> impl Iterator<Item = Breach<'_>> {
    file_gauges(file).chain(scope_gauges(file))
}

fn overage(gauge: Gauge) -> u64 {
    gauge.count.saturating_sub(gauge.limit)
}

/// Ratios compare by cross-multiplication, so no float rounds a tie.
fn ratio_cmp(a: Gauge, b: Gauge) -> Ordering {
    match (a.limit, b.limit) {
        (0, 0) => Ordering::Equal,
        (0, _) => Ordering::Greater,
        (_, 0) => Ordering::Less,
        _ => (u128::from(a.count) * u128::from(b.limit))
            .cmp(&(u128::from(b.count) * u128::from(a.limit))),
    }
}

fn worse(a: Gauge, b: Gauge) -> bool {
    ratio_cmp(a, b)
        .then_with(|| overage(a).cmp(&overage(b)))
        .is_gt()
}

fn worst(file: &FileReport) -> Option<Breach<'_>> {
    rows(file).reduce(|worst, row| {
        if worse(row.gauge, worst.gauge) {
            row
        } else {
            worst
        }
    })
}

fn file_status(file: &FileReport) -> Status {
    worst(file).map_or(Status::Ok, |row| row.status)
}

fn scope_status(scope: &ScopeGauge) -> Status {
    scope
        .lines
        .iter()
        .chain(&scope.bytes)
        .copied()
        .map(Status::of)
        .max()
        .unwrap_or(Status::Ok)
}

fn total_file_over(files: &[&FileReport], pick: fn(&FileReport) -> Option<Gauge>) -> u64 {
    files
        .iter()
        .filter_map(|file| pick(file))
        .filter(|gauge| gauge.breached)
        .map(overage)
        .sum()
}

/// Line or byte overages per measure over every reported file.
fn scope_overages<'a>(
    files: &[&'a FileReport],
    pick: fn(&ScopeGauge) -> Option<Gauge>,
) -> BTreeMap<&'a str, u64> {
    let mut overages: BTreeMap<&str, u64> = BTreeMap::new();
    for scope in files.iter().flat_map(|file| &file.scopes) {
        if let Some(gauge) = pick(scope).filter(|gauge| gauge.breached) {
            *overages.entry(scope.scope.as_str()).or_default() += overage(gauge);
        }
    }
    overages
}

fn write_breach(writer: &mut dyn Write, path: &std::path::Path, breach: &Breach<'_>) -> Result<()> {
    let reset = anstyle::Reset;
    let (count, limit) = (breach.gauge.count, breach.gauge.limit);
    let label = breach
        .scope
        .map_or_else(String::new, |scope| format!("{scope} "));
    let note = breach
        .message
        .map_or_else(String::new, |message| format!("; {message}"));
    let location = match breach.range {
        Some((start, end)) => format!("{}:{start}-{end}", path.display()),
        None => path.display().to_string(),
    };
    let (unit, cap) = (breach.unit, breach.cap);
    let marker = match breach.status {
        Status::Over => format!("{STYLE_RED}---{reset} "),
        Status::Near => format!("{STYLE_YELLOW}~~~{reset} "),
        Status::Ok => String::new(),
    };
    if breach.status == Status::Over {
        let over = overage(breach.gauge);
        writeln!(
            writer,
            "{marker}{STYLE_BOLD}{location}{reset}: {label}{count} {unit} ({cap}: {limit}, {STYLE_YELLOW}+{over} over{reset}{note})",
        )?;
    } else {
        let pct = count.saturating_mul(100).checked_div(limit).unwrap_or(100);
        writeln!(
            writer,
            "{marker}{STYLE_BOLD}{location}{reset}: {label}{count} {unit} ({cap}: {limit}, {STYLE_YELLOW}{pct}% of limit{reset}{note})",
        )?;
    }
    Ok(())
}

/// The `top` files with the least headroom, worst gauge first.
fn selected(report: &CheckReport, top: usize) -> Vec<(&FileReport, Breach<'_>)> {
    let mut selected: Vec<(&FileReport, Breach<'_>)> = report
        .files
        .iter()
        .filter_map(|file| worst(file).map(|row| (file, row)))
        .collect();
    selected.sort_by(|(left, left_row), (right, right_row)| {
        ratio_cmp(right_row.gauge, left_row.gauge)
            .then_with(|| overage(right_row.gauge).cmp(&overage(left_row.gauge)))
            .then_with(|| left.path.cmp(&right.path))
    });
    selected.truncate(top);
    selected
}

fn print_text(writer: &mut dyn Write, report: &CheckReport, top: Option<usize>) -> Result<()> {
    if let Some(top) = top {
        return print_top_text(writer, report, top);
    }
    let reset = anstyle::Reset;
    let reported: Vec<&FileReport> = report
        .files
        .iter()
        .filter(|file| file.has_breaches())
        .collect();
    for file in &reported {
        let mut messaged = BTreeSet::new();
        for mut breach in rows(file).filter(|row| row.gauge.breached) {
            let measure = breach.scope.unwrap_or("file");
            if !messaged.insert(measure) {
                breach.message = None;
            }
            write_breach(writer, &file.path, &breach)?;
        }
    }
    if reported.is_empty() {
        writeln!(writer, "{STYLE_GREEN}All files within size limits.{reset}")?;
        return Ok(());
    }
    writeln!(
        writer,
        "\n{STYLE_RED}{} file(s) reported.{reset} Consider refactoring.",
        reported.len()
    )?;
    let lines_over = total_file_over(&reported, |file| file.lines);
    if lines_over > 0 {
        writeln!(writer, "{STYLE_RED}+{lines_over} lines over limit.{reset}")?;
    }
    let bytes_over = total_file_over(&reported, |file| file.bytes);
    if bytes_over > 0 {
        writeln!(writer, "{STYLE_RED}+{bytes_over} bytes over limit.{reset}")?;
    }
    for (measure, over) in scope_overages(&reported, |scope| scope.lines) {
        if over > 0 {
            let unit = if over == 1 { "line" } else { "lines" };
            writeln!(
                writer,
                "{STYLE_RED}+{over} {unit} over the {measure} limit.{reset}"
            )?;
        }
    }
    for (measure, over) in scope_overages(&reported, |scope| scope.bytes) {
        if over > 0 {
            let unit = if over == 1 { "byte" } else { "bytes" };
            writeln!(
                writer,
                "{STYLE_RED}+{over} {unit} over the {measure} limit.{reset}"
            )?;
        }
    }
    Ok(())
}

fn print_top_text(writer: &mut dyn Write, report: &CheckReport, top: usize) -> Result<()> {
    let selected = selected(report, top);
    for (file, row) in &selected {
        let mut row = *row;
        if row.status == Status::Ok {
            row.message = None;
        }
        write_breach(writer, &file.path, &row)?;
    }
    let over = selected
        .iter()
        .filter(|(_, row)| row.status == Status::Over)
        .count();
    let noun = if selected.len() == 1 { "file" } else { "files" };
    writeln!(
        writer,
        "{} closest {noun}; {over} over limit.",
        selected.len()
    )?;
    Ok(())
}

fn json_file(file: &FileReport, all_scopes: bool) -> JsonFileReport {
    JsonFileReport {
        path: file.path.to_string_lossy().into_owned(),
        language: file.language.clone(),
        message: file
            .message
            .as_deref()
            .and_then(non_empty)
            .map(str::to_owned),
        lines: file.lines.map(|gauge| gauge.count),
        limit: file.lines.map(|gauge| gauge.limit),
        baseline_limit: file.lines.map(|gauge| gauge.baseline_limit),
        bytes: file.bytes.map(|gauge| gauge.count),
        max_bytes: file.bytes.map(|gauge| gauge.limit),
        baseline_max_bytes: file.bytes.map(|gauge| gauge.baseline_limit),
        status: file_status(file).as_str(),
        scopes: file
            .scopes
            .iter()
            .filter(|scope| all_scopes || scope.breached())
            .map(|scope| JsonScopeGauge {
                scope: scope.scope.clone(),
                start: scope.start,
                end: scope.end,
                count: scope.lines.map(|gauge| gauge.count),
                limit: scope.lines.map(|gauge| gauge.limit),
                baseline_limit: scope.lines.map(|gauge| gauge.baseline_limit),
                bytes: scope.bytes.map(|gauge| gauge.count),
                max_bytes: scope.bytes.map(|gauge| gauge.limit),
                baseline_max_bytes: scope.bytes.map(|gauge| gauge.baseline_limit),
                status: scope_status(scope).as_str(),
                message: scope.message.clone(),
            })
            .collect(),
    }
}

fn print_json(writer: &mut dyn Write, report: &CheckReport, top: Option<usize>) -> Result<()> {
    let files: Vec<JsonFileReport> = match top {
        Some(top) => selected(report, top)
            .iter()
            .map(|(file, _)| json_file(file, true))
            .collect(),
        None => report
            .files
            .iter()
            .filter(|file| file.has_breaches())
            .map(|file| json_file(file, false))
            .collect(),
    };
    serde_json::to_writer_pretty(&mut *writer, &files)?;
    writeln!(writer)?;
    Ok(())
}

fn print_paths(writer: &mut dyn Write, report: &CheckReport) -> Result<()> {
    for file in report.files.iter().filter(|file| file.has_breaches()) {
        writeln!(writer, "{}", file.path.display())?;
    }
    Ok(())
}

#[cfg(test)]
mod tests;

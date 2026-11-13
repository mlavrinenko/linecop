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
    message: String,
}

/// Prints breaching gauges; ok ones stay in the report for later selection.
///
/// # Errors
/// Fails if writing to the output fails.
pub fn print(writer: &mut dyn Write, report: &CheckReport, format: Format) -> Result<()> {
    match format {
        Format::Text => print_text(writer, report),
        Format::Json => print_json(writer, report),
        Format::Paths => print_paths(writer, report),
    }
}

/// A reported gauge with the words naming its unit and its cap.
struct Breach<'a> {
    gauge: Gauge,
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

fn file_breaches(file: &FileReport) -> impl Iterator<Item = Breach<'_>> {
    let message = file.message.as_deref().and_then(non_empty);
    let lines = file
        .lines
        .filter(|gauge| gauge.breached)
        .map(|gauge| Breach {
            gauge,
            scope: None,
            unit: "lines",
            cap: "limit",
            message,
            range: None,
        });
    let bytes = file
        .bytes
        .filter(|gauge| gauge.breached)
        .map(|gauge| Breach {
            gauge,
            scope: None,
            unit: "bytes",
            cap: "max_bytes",
            message,
            range: None,
        });
    lines.into_iter().chain(bytes)
}

fn scope_breaches(file: &FileReport) -> impl Iterator<Item = Breach<'_>> {
    file.scopes
        .iter()
        .filter(|scope| scope.breached())
        .flat_map(|scope| {
            let range = scope.start.zip(scope.end);
            let message = non_empty(&scope.message);
            let lines = scope
                .lines
                .filter(|gauge| gauge.breached)
                .map(|gauge| Breach {
                    gauge,
                    scope: Some(&scope.scope),
                    unit: "lines",
                    cap: "limit",
                    message,
                    range,
                });
            let bytes = scope
                .bytes
                .filter(|gauge| gauge.breached)
                .map(|gauge| Breach {
                    gauge,
                    scope: Some(&scope.scope),
                    unit: "bytes",
                    cap: "max_bytes",
                    message,
                    range,
                });
            lines.into_iter().chain(bytes)
        })
}

fn total_file_over(files: &[&FileReport], pick: fn(&FileReport) -> Option<Gauge>) -> u64 {
    files
        .iter()
        .filter_map(|file| pick(file))
        .filter(|gauge| gauge.breached)
        .map(|gauge| gauge.count.saturating_sub(gauge.limit))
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
            *overages.entry(scope.scope.as_str()).or_default() +=
                gauge.count.saturating_sub(gauge.limit);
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
    if count > limit {
        let over = count - limit;
        writeln!(
            writer,
            "{STYLE_RED}---{reset} {STYLE_BOLD}{location}{reset}: {label}{count} {unit} ({cap}: {limit}, {STYLE_YELLOW}+{over} over{reset}{note})",
        )?;
    } else {
        let pct = count.saturating_mul(100).checked_div(limit).unwrap_or(100);
        writeln!(
            writer,
            "{STYLE_YELLOW}~~~{reset} {STYLE_BOLD}{location}{reset}: {label}{count} {unit} ({cap}: {limit}, {STYLE_YELLOW}{pct}% of limit{reset}{note})",
        )?;
    }
    Ok(())
}

fn print_text(writer: &mut dyn Write, report: &CheckReport) -> Result<()> {
    let reset = anstyle::Reset;
    let reported: Vec<&FileReport> = report
        .files
        .iter()
        .filter(|file| file.has_breaches())
        .collect();
    for file in &reported {
        let mut messaged = BTreeSet::new();
        for mut breach in file_breaches(file).chain(scope_breaches(file)) {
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

fn print_json(writer: &mut dyn Write, report: &CheckReport) -> Result<()> {
    let files: Vec<JsonFileReport> = report
        .files
        .iter()
        .filter(|file| file.has_breaches())
        .map(|file| JsonFileReport {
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
            scopes: file
                .scopes
                .iter()
                .filter(|scope| scope.breached())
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
                    message: scope.message.clone(),
                })
                .collect(),
        })
        .collect();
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

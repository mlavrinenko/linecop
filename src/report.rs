use std::io::Write;

use anstyle::{AnsiColor, Style};
use anyhow::Result;
use serde::Serialize;

use crate::checker::{Gauge, ScopeGauge, Violation};

const STYLE_BOLD: Style = Style::new().bold();
const STYLE_RED: Style = AnsiColor::Red.on_default().bold();
const STYLE_GREEN: Style = AnsiColor::Green.on_default().bold();
const STYLE_YELLOW: Style = AnsiColor::Yellow.on_default();

/// Output format for violation reports.
#[derive(Debug, Clone, Copy, Default, clap::ValueEnum)]
pub enum Format {
    /// Human-readable text output.
    #[default]
    Text,
    /// JSON array of violations.
    Json,
    /// Paths only, one per line (for piping to other tools).
    Paths,
}

#[derive(Serialize)]
struct JsonViolation {
    path: String,
    language: String,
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

/// Prints violations to the given writer.
///
/// # Errors
///
/// Returns an error if writing to the output fails.
pub fn print(writer: &mut dyn Write, violations: &[Violation], format: Format) -> Result<()> {
    match format {
        Format::Text => print_text(writer, violations),
        Format::Json => print_json(writer, violations),
        Format::Paths => print_paths(writer, violations),
    }
}

/// A breached gauge with the words naming its unit and its cap.
struct Breach<'a> {
    gauge: Gauge,
    /// The scope's name, printed before the count for a scope gauge.
    scope: Option<&'a str>,
    unit: &'a str,
    cap: &'a str,
    /// The scope's message, printed after the numbers.
    message: Option<&'a str>,
    /// First and last line of a block gauge, 1-based and inclusive.
    range: Option<(u64, u64)>,
}

fn file_breaches(vv: &Violation) -> impl Iterator<Item = Breach<'_>> {
    let lines = vv.lines.map(|gauge| Breach {
        gauge,
        scope: None,
        unit: "lines",
        cap: "limit",
        message: None,
        range: None,
    });
    let bytes = vv.bytes.map(|gauge| Breach {
        gauge,
        scope: None,
        unit: "bytes",
        cap: "max_bytes",
        message: None,
        range: None,
    });
    lines
        .into_iter()
        .chain(bytes)
        .filter(|breach| breach.gauge.breached)
}

fn scope_breaches(vv: &Violation) -> impl Iterator<Item = Breach<'_>> {
    vv.scopes.iter().flat_map(|scope| {
        let range = scope.start.zip(scope.end);
        let lines = scope.lines.map(|gauge| Breach {
            gauge,
            scope: Some(&scope.scope),
            unit: "lines",
            cap: "limit",
            message: Some(&scope.message),
            range,
        });
        let bytes = scope.bytes.map(|gauge| Breach {
            gauge,
            scope: Some(&scope.scope),
            unit: "bytes",
            cap: "max_bytes",
            message: Some(&scope.message),
            range,
        });
        lines
            .into_iter()
            .chain(bytes)
            .filter(|breach| breach.gauge.breached)
    })
}

fn total_over(violations: &[Violation], pick: fn(&Violation) -> Option<Gauge>) -> u64 {
    violations
        .iter()
        .filter_map(pick)
        .filter(|gauge| gauge.breached)
        .map(|gauge| gauge.count.saturating_sub(gauge.limit))
        .sum()
}

fn total_scope_over(
    violations: &[Violation],
    pick: fn(&ScopeGauge) -> Option<Gauge>,
    keep: fn(&ScopeGauge) -> bool,
) -> u64 {
    violations
        .iter()
        .flat_map(|vv| &vv.scopes)
        .filter(|scope| keep(scope))
        .filter_map(pick)
        .filter(|gauge| gauge.breached)
        .map(|gauge| gauge.count.saturating_sub(gauge.limit))
        .sum()
}

/// Whether a scope gauge reports one comment block rather than a whole file.
fn is_block_comment(scope: &ScopeGauge) -> bool {
    scope.scope == "comment" && scope.start.is_some() && scope.end.is_some()
}

fn write_breach(writer: &mut dyn Write, path: &std::path::Path, breach: &Breach<'_>) -> Result<()> {
    let reset = anstyle::Reset;
    let (count, limit) = (breach.gauge.count, breach.gauge.limit);
    let label = breach
        .scope
        .map_or_else(String::new, |scope| format!("{scope} "));
    let note = match breach.message {
        Some(message) if !message.is_empty() => format!("; {message}"),
        _ => String::new(),
    };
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

fn print_text(writer: &mut dyn Write, violations: &[Violation]) -> Result<()> {
    let reset = anstyle::Reset;
    for vv in violations {
        for breach in file_breaches(vv).chain(scope_breaches(vv)) {
            write_breach(writer, &vv.path, &breach)?;
        }
    }
    if violations.is_empty() {
        writeln!(writer, "{STYLE_GREEN}All files within size limits.{reset}")?;
    } else {
        writeln!(
            writer,
            "\n{STYLE_RED}{} file(s) reported.{reset} Consider refactoring.",
            violations.len()
        )?;
        let lines_over = total_over(violations, |vv| vv.lines);
        if lines_over > 0 {
            writeln!(writer, "{STYLE_RED}+{lines_over} lines over limit.{reset}")?;
        }
        let bytes_over = total_over(violations, |vv| vv.bytes);
        if bytes_over > 0 {
            writeln!(writer, "{STYLE_RED}+{bytes_over} bytes over limit.{reset}")?;
        }
        let block_lines_over = total_scope_over(violations, |scope| scope.lines, is_block_comment);
        if block_lines_over > 0 {
            writeln!(
                writer,
                "{STYLE_RED}+{block_lines_over} comment-block lines over limit.{reset}"
            )?;
        }
        let comment_lines_over = total_scope_over(
            violations,
            |scope| scope.lines,
            |scope| !is_block_comment(scope),
        );
        if comment_lines_over > 0 {
            writeln!(
                writer,
                "{STYLE_RED}+{comment_lines_over} comment lines over limit.{reset}"
            )?;
        }
        let scope_bytes_over = total_scope_over(violations, |scope| scope.bytes, is_block_comment);
        if scope_bytes_over > 0 {
            writeln!(
                writer,
                "{STYLE_RED}+{scope_bytes_over} comment bytes over limit.{reset}"
            )?;
        }
    }
    Ok(())
}

fn print_json(writer: &mut dyn Write, violations: &[Violation]) -> Result<()> {
    let json_violations: Vec<JsonViolation> = violations
        .iter()
        .map(|vv| JsonViolation {
            path: vv.path.to_string_lossy().into_owned(),
            language: vv.language.clone(),
            lines: vv.lines.map(|gg| gg.count),
            limit: vv.lines.map(|gg| gg.limit),
            baseline_limit: vv.lines.map(|gg| gg.baseline_limit),
            bytes: vv.bytes.map(|gg| gg.count),
            max_bytes: vv.bytes.map(|gg| gg.limit),
            baseline_max_bytes: vv.bytes.map(|gg| gg.baseline_limit),
            scopes: vv
                .scopes
                .iter()
                .map(|scope| JsonScopeGauge {
                    scope: scope.scope.clone(),
                    start: scope.start,
                    end: scope.end,
                    count: scope.lines.map(|gg| gg.count),
                    limit: scope.lines.map(|gg| gg.limit),
                    baseline_limit: scope.lines.map(|gg| gg.baseline_limit),
                    bytes: scope.bytes.map(|gg| gg.count),
                    max_bytes: scope.bytes.map(|gg| gg.limit),
                    baseline_max_bytes: scope.bytes.map(|gg| gg.baseline_limit),
                    message: scope.message.clone(),
                })
                .collect(),
        })
        .collect();
    serde_json::to_writer_pretty(&mut *writer, &json_violations)?;
    writeln!(writer)?;
    Ok(())
}

fn print_paths(writer: &mut dyn Write, violations: &[Violation]) -> Result<()> {
    for vv in violations {
        writeln!(writer, "{}", vv.path.display())?;
    }
    Ok(())
}

#[cfg(test)]
mod tests;

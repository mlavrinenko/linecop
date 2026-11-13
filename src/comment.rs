//! Comment block extraction with ast-grep's tree-sitter grammars.

use std::fs;
use std::ops::Range;
use std::path::Path;
use std::str::FromStr as _;

use anyhow::{Context as _, Result, anyhow};
use ast_grep_core::Node;
use ast_grep_core::tree_sitter::StrDoc;
use ast_grep_language::SupportLang;

use crate::config::Gap;

/// One block of comment lines.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CommentBlock {
    /// First comment line, 1-based and inclusive.
    pub start: u64,
    /// Last comment line, 1-based and inclusive.
    pub end: u64,
    /// Comment lines inside the block, blank lines in block comments included.
    pub lines: u64,
    /// Bytes of comment text on the block's counted lines, delimiters included,
    /// code-sharing portions, line terminators and gap whitespace excluded.
    pub bytes: u64,
}

/// Tokei display names that [`SupportLang::from_str`] does not resolve.
/// `C++`, `JSX`, and `TSX` round-trip through aliases; the shell names share
/// the Bash grammar.
const EXPLICIT: &[(&str, SupportLang)] = &[
    ("C#", SupportLang::CSharp),
    ("C Header", SupportLang::C),
    ("C++ Header", SupportLang::Cpp),
    ("Korn shell", SupportLang::Bash),
    ("Shell", SupportLang::Bash),
    ("Zsh", SupportLang::Bash),
];

/// The ast-grep grammar for a tokei language in the comment-cap table.
#[must_use]
pub fn grammar_for(language: &str) -> Option<SupportLang> {
    let grammar = EXPLICIT
        .iter()
        .find_map(|(name, grammar)| (*name == language).then_some(*grammar))
        .or_else(|| SupportLang::from_str(language).ok())?;
    in_comment_table(grammar).then_some(grammar)
}

/// Whether a grammar belongs to the comment-cap table. Markdown's prose is
/// tokei's own count, and JSON stays out even though ast-grep's grammar has an
/// optional comment extension.
fn in_comment_table(grammar: SupportLang) -> bool {
    !matches!(grammar, SupportLang::Json | SupportLang::Markdown)
}

/// The grammar for `language`, or an error naming the language and scope.
///
/// # Errors
/// Fails when tokei's language is not in the comment-cap table.
pub fn require(language: &str, scope: &str) -> Result<SupportLang> {
    grammar_for(language).ok_or_else(|| {
        anyhow!(
            "unsupported language {language:?} for scope {scope:?}: \
             not in the comment-cap table"
        )
    })
}

/// Extracts merged blocks, naming `scope` in errors; `contains` filters nodes.
///
/// # Errors
/// Fails without a grammar, or when the file is unreadable or unparsable.
pub fn extract(
    path: &Path,
    language: &str,
    scope: &str,
    gap: Gap,
    contains: Option<&str>,
) -> Result<Vec<CommentBlock>> {
    let grammar = require(language, scope)?;
    let source =
        fs::read_to_string(path).with_context(|| format!("failed to read {}", path.display()))?;
    extract_from_source(&source, grammar, gap, contains)
        .with_context(|| format!("failed to parse comments in {}", path.display()))
}

/// Extracts merged blocks from `source`; `contains` filters comment nodes.
///
/// # Errors
/// Fails when `grammar` cannot parse the source.
pub fn extract_from_source(
    source: &str,
    grammar: SupportLang,
    gap: Gap,
    contains: Option<&str>,
) -> Result<Vec<CommentBlock>> {
    let source = source.strip_prefix('\u{feff}').unwrap_or(source);
    let doc = StrDoc::try_new(source, grammar).map_err(|err| anyhow!("{err}"))?;
    let root = ast_grep_core::AstGrep::doc(doc);
    let ranges = merge_overlaps(collect_comments(&root.root(), contains));
    Ok(build_blocks(source, &ranges, gap))
}

/// Collects the outermost comment node ranges, leaving nested ones out and
/// dropping nodes that do not hold `contains` when it is set.
fn collect_comments(
    root: &Node<'_, StrDoc<SupportLang>>,
    contains: Option<&str>,
) -> Vec<Range<usize>> {
    let mut ranges = Vec::new();
    let mut work = vec![root.clone()];
    while let Some(node) = work.pop() {
        if node.kind().contains("comment") {
            if contains.is_none_or(|needle| node.text().contains(needle)) {
                ranges.push(node.range());
            }
            continue;
        }
        work.extend(node.children());
    }
    ranges
}

/// Sorts comment ranges and folds overlapping ones together.
fn merge_overlaps(mut ranges: Vec<Range<usize>>) -> Vec<Range<usize>> {
    ranges.sort_unstable_by_key(|range| (range.start, range.end));
    let mut merged: Vec<Range<usize>> = Vec::with_capacity(ranges.len());
    for range in ranges {
        if let Some(last) = merged.last_mut()
            && range.start < last.end
        {
            last.end = last.end.max(range.end);
            continue;
        }
        merged.push(range);
    }
    merged
}

/// One line's comment status and the bytes of comment text on it.
struct LineScan {
    comment: bool,
    bytes: u64,
}

/// A run of comment lines before conversion to a [`CommentBlock`].
struct LineBlock {
    start_row: usize,
    end_row: usize,
    lines: u64,
    bytes: u64,
}

impl LineBlock {
    fn at(row: usize, bytes: u64) -> Self {
        Self {
            start_row: row,
            end_row: row,
            lines: 1,
            bytes,
        }
    }

    fn push(&mut self, row: usize, bytes: u64) {
        self.end_row = row;
        self.lines += 1;
        self.bytes += bytes;
    }

    fn into_block(self) -> CommentBlock {
        CommentBlock {
            start: as_u64(self.start_row + 1),
            end: as_u64(self.end_row + 1),
            lines: self.lines,
            bytes: self.bytes,
        }
    }
}

/// Builds blocks from comment lines, joining nodes separated by blank gaps.
fn build_blocks(source: &str, ranges: &[Range<usize>], gap: Gap) -> Vec<CommentBlock> {
    if ranges.is_empty() {
        return Vec::new();
    }
    let lines: Vec<&str> = source.split('\n').collect();
    let starts = line_starts(&lines);
    let scans: Vec<LineScan> = lines
        .iter()
        .zip(starts)
        .map(|(line, start)| scan_line(line, start, ranges))
        .collect();
    group_lines(&scans, &lines, gap)
        .into_iter()
        .map(LineBlock::into_block)
        .collect()
}

fn line_starts(lines: &[&str]) -> Vec<usize> {
    let mut starts = Vec::with_capacity(lines.len());
    let mut offset = 0;
    for line in lines {
        starts.push(offset);
        offset += line.len() + 1;
    }
    starts
}

/// Whether `line` holds nothing but comment text and whitespace. A blank line
/// inside a multi-line comment counts; a blank line between nodes does not.
fn scan_line(line: &str, start: usize, ranges: &[Range<usize>]) -> LineScan {
    let content = line.strip_suffix('\r').unwrap_or(line);
    let comment = if content.trim().is_empty() {
        covered(start, ranges)
    } else {
        content
            .char_indices()
            .all(|(offset, ch)| ch.is_whitespace() || covered(start + offset, ranges))
    };
    LineScan {
        comment,
        bytes: if comment {
            comment_bytes(content, start, ranges)
        } else {
            0
        },
    }
}

/// Finds the range holding `offset` by binary search over the sorted ranges.
fn covered(offset: usize, ranges: &[Range<usize>]) -> bool {
    let index = ranges.partition_point(|range| range.end <= offset);
    ranges.get(index).is_some_and(|range| range.start <= offset)
}

/// Sums the comment bytes on one line, skipping indentation, code and the line
/// terminator. Whitespace inside a block comment is comment text.
fn comment_bytes(line: &str, start: usize, ranges: &[Range<usize>]) -> u64 {
    let end = start + line.len();
    let mut index = ranges.partition_point(|range| range.end <= start);
    let mut bytes = 0;
    while let Some(range) = ranges.get(index) {
        if range.start >= end {
            break;
        }
        let from = range.start.max(start);
        let to = range.end.min(end);
        if from < to {
            bytes += as_u64(to - from);
        }
        index += 1;
    }
    bytes
}

fn group_lines(scans: &[LineScan], lines: &[&str], gap: Gap) -> Vec<LineBlock> {
    let mut grouped = Vec::new();
    let mut current: Option<LineBlock> = None;
    for (row, scan) in scans.iter().enumerate() {
        if !scan.comment {
            continue;
        }
        match current.as_mut() {
            Some(block) if joins(block.end_row, row, lines, gap) => block.push(row, scan.bytes),
            _ => {
                if let Some(block) = current.replace(LineBlock::at(row, scan.bytes)) {
                    grouped.push(block);
                }
            }
        }
    }
    if let Some(block) = current {
        grouped.push(block);
    }
    grouped
}

/// Two comment lines join when every line between them is blank and at most
/// `gap` blank lines separate them.
fn joins(previous: usize, next: usize, lines: &[&str], gap: Gap) -> bool {
    let between = next.saturating_sub(previous + 1);
    if between == 0 {
        return true;
    }
    let allowed = match gap {
        Gap::Any => usize::MAX,
        Gap::Max(max) => usize::try_from(max).unwrap_or(usize::MAX),
    };
    between <= allowed
        && lines
            .get(previous + 1..next)
            .is_some_and(|between| between.iter().all(|line| line.trim().is_empty()))
}

fn as_u64(value: usize) -> u64 {
    u64::try_from(value).unwrap_or(u64::MAX)
}

#[cfg(test)]
mod tests;

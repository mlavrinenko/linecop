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
    /// Bytes of the comment nodes' text, delimiters included.
    pub bytes: u64,
}

/// Tokei display names that [`SupportLang::from_str`] does not know.
const EXPLICIT: &[(&str, SupportLang)] = &[
    ("C#", SupportLang::CSharp),
    ("C++", SupportLang::Cpp),
    ("C Header", SupportLang::C),
    ("C++ Header", SupportLang::Cpp),
    ("JSX", SupportLang::JavaScript),
    ("TSX", SupportLang::Tsx),
];

/// The ast-grep grammar for a tokei language whose grammar has comment nodes.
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
///
/// Returns an error when tokei's language is not in the comment-cap table.
pub fn require(language: &str, scope: &str) -> Result<SupportLang> {
    grammar_for(language).ok_or_else(|| {
        anyhow!(
            "unsupported language {language:?} for scope {scope:?}: \
             not in the comment-cap table"
        )
    })
}

/// Extracts merged comment blocks from a file tokei counts as `language`.
///
/// # Errors
///
/// Returns an error when the language has no comment grammar, the file is not
/// UTF-8, or the grammar cannot parse it.
pub fn extract(path: &Path, language: &str, gap: Gap) -> Result<Vec<CommentBlock>> {
    let grammar = require(language, "comment")?;
    let source = fs::read_to_string(path)
        .with_context(|| format!("failed to read {} as UTF-8", path.display()))?;
    extract_from_source(&source, grammar, gap)
        .with_context(|| format!("failed to parse comments in {}", path.display()))
}

fn extract_from_source(source: &str, grammar: SupportLang, gap: Gap) -> Result<Vec<CommentBlock>> {
    let doc = StrDoc::try_new(source, grammar).map_err(|err| anyhow!("{err}"))?;
    let root = ast_grep_core::AstGrep::doc(doc);
    let mut raw = Vec::new();
    collect_comments(&root.root(), &mut raw);
    Ok(build_blocks(source, raw, gap))
}

/// A comment node's byte range and 0-based line span.
#[derive(Debug, Clone)]
struct RawComment {
    range: Range<usize>,
    start_row: usize,
    end_row: usize,
    bytes: u64,
}

impl RawComment {
    fn new(node: &Node<'_, StrDoc<SupportLang>>) -> Self {
        let (start_row, _) = node.start_pos().byte_point();
        let (end_row, _) = node.end_pos().byte_point();
        // Some grammars put the line terminator inside a line comment's node.
        let text = node.text();
        let bytes = text.trim_end_matches(['\r', '\n']).len();
        Self {
            range: node.range(),
            start_row,
            end_row,
            bytes: as_u64(bytes),
        }
    }

    fn bytes(&self) -> u64 {
        self.bytes
    }
}

/// Collects the outermost comment nodes, leaving nested ones out.
fn collect_comments(node: &Node<'_, StrDoc<SupportLang>>, out: &mut Vec<RawComment>) {
    if node.kind().contains("comment") {
        out.push(RawComment::new(node));
        return;
    }
    for child in node.children() {
        collect_comments(&child, out);
    }
}

/// Sorts comment nodes and folds overlapping ranges together.
fn merge_overlaps(mut raw: Vec<RawComment>) -> Vec<RawComment> {
    raw.sort_unstable_by_key(|comment| (comment.range.start, comment.range.end));
    let mut merged: Vec<RawComment> = Vec::with_capacity(raw.len());
    for comment in raw {
        if let Some(last) = merged.last_mut()
            && comment.range.start < last.range.end
        {
            last.range.end = last.range.end.max(comment.range.end);
            last.end_row = last.end_row.max(comment.end_row);
            continue;
        }
        merged.push(comment);
    }
    merged
}

/// A run of comment lines before byte attribution.
struct LineBlock {
    start_row: usize,
    end_row: usize,
    lines: u64,
}

impl LineBlock {
    fn at(row: usize) -> Self {
        Self {
            start_row: row,
            end_row: row,
            lines: 1,
        }
    }
}

/// Builds blocks from comment lines, joining nodes separated by blank gaps.
fn build_blocks(source: &str, raw: Vec<RawComment>, gap: Gap) -> Vec<CommentBlock> {
    let raw = merge_overlaps(raw);
    if raw.is_empty() {
        return Vec::new();
    }
    let lines: Vec<&str> = source.split('\n').collect();
    let starts = line_starts(source);
    let comment: Vec<bool> = lines
        .iter()
        .zip(&starts)
        .enumerate()
        .map(|(row, (line, &start))| is_comment_line(line, start, row, &raw))
        .collect();
    let grouped = group_lines(&comment, &lines, gap);
    with_bytes(&raw, &comment, &grouped)
}

fn line_starts(source: &str) -> Vec<usize> {
    let mut starts = Vec::new();
    let mut offset = 0;
    for line in source.split('\n') {
        starts.push(offset);
        offset += line.len() + 1;
    }
    starts
}

/// Whether `line` holds nothing but comment text and whitespace. A blank line
/// inside a multi-line comment counts; a blank line between nodes does not.
fn is_comment_line(line: &str, start: usize, row: usize, raw: &[RawComment]) -> bool {
    if line.trim().is_empty() {
        return raw
            .iter()
            .any(|comment| comment.start_row < row && row < comment.end_row);
    }
    line.char_indices()
        .all(|(offset, ch)| ch.is_whitespace() || covered(start + offset, raw))
}

fn covered(offset: usize, raw: &[RawComment]) -> bool {
    raw.iter().any(|comment| comment.range.contains(&offset))
}

fn group_lines(comment: &[bool], lines: &[&str], gap: Gap) -> Vec<LineBlock> {
    let mut grouped = Vec::new();
    let mut current: Option<LineBlock> = None;
    for (row, &is_comment) in comment.iter().enumerate() {
        if !is_comment {
            continue;
        }
        match current.as_mut() {
            Some(block) if joins(block.end_row, row, lines, gap) => {
                block.end_row = row;
                block.lines += 1;
            }
            _ => {
                if let Some(block) = current.replace(LineBlock::at(row)) {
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

/// Adds node bytes to the block holding the node's first comment line.
fn with_bytes(raw: &[RawComment], comment: &[bool], grouped: &[LineBlock]) -> Vec<CommentBlock> {
    let mut bytes = vec![0_u64; grouped.len()];
    for node in raw {
        let Some(first) = first_comment_row(node, comment) else {
            continue;
        };
        let index = grouped
            .iter()
            .position(|block| block.start_row <= first && first <= block.end_row);
        if let Some(slot) = index.and_then(|index| bytes.get_mut(index)) {
            *slot += node.bytes();
        }
    }
    grouped
        .iter()
        .zip(bytes)
        .map(|(block, bytes)| CommentBlock {
            start: as_u64(block.start_row + 1),
            end: as_u64(block.end_row + 1),
            lines: block.lines,
            bytes,
        })
        .collect()
}

fn first_comment_row(node: &RawComment, comment: &[bool]) -> Option<usize> {
    (node.start_row..=node.end_row).find(|&row| comment.get(row).copied().unwrap_or(false))
}

fn as_u64(value: usize) -> u64 {
    u64::try_from(value).unwrap_or(u64::MAX)
}

#[cfg(test)]
mod tests;

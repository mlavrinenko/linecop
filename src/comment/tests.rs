#![allow(clippy::indexing_slicing)]

use std::path::Path;

use ast_grep_language::SupportLang;

use super::{CommentBlock, extract, extract_from_source, grammar_for, require};
use crate::config::Gap;

fn blocks(source: &str, gap: Gap) -> Vec<CommentBlock> {
    extract_from_source(source, SupportLang::Rust, gap).expect("extract")
}

fn only(source: &str, gap: Gap) -> CommentBlock {
    let mut found = blocks(source, gap);
    assert_eq!(found.len(), 1, "{found:?}");
    found.remove(0)
}

fn byte_len(text: &str) -> u64 {
    u64::try_from(text.len()).expect("byte length")
}

fn expect_block(start: u64, end: u64, lines: u64, bytes: u64) -> CommentBlock {
    CommentBlock {
        start,
        end,
        lines,
        bytes,
    }
}

#[test]
fn line_comments_merge_into_one_block() {
    let block = only("// one\n// two\nfn main() {}\n", Gap::Any);
    assert_eq!(block, expect_block(1, 2, 2, 12));
}

#[test]
fn block_comments_count_every_line() {
    let block = only("/* one\n   two */\nfn main() {}\n", Gap::Any);
    assert_eq!(
        block,
        expect_block(1, 2, 2, byte_len("/* one\n   two */")),
        "delimiters and inner text are bytes, the newline is not"
    );
}

#[test]
fn a_leading_blank_line_offsets_the_range() {
    let block = only("\n// one\n", Gap::Any);
    assert_eq!(block, expect_block(2, 2, 1, byte_len("// one")));
}

#[test]
fn rust_doc_comments_are_one_node_not_marker_children() {
    let source = "/// docs\n/// more\nfn f() {}\n";
    let block = only(source, Gap::Any);
    assert_eq!(
        block,
        expect_block(1, 2, 2, byte_len("/// docs") + byte_len("/// more"))
    );
}

#[test]
fn nested_comment_delimiters_stay_in_one_node() {
    let source = "/* outer /* inner */ still outer */\nfn f() {}\n";
    let block = only(source, Gap::Any);
    assert_eq!(
        block,
        expect_block(1, 1, 1, byte_len("/* outer /* inner */ still outer */"))
    );
}

#[test]
fn trailing_comments_after_code_are_not_blocks() {
    let source = "let x = 1; // note\nlet y = 2; /* note */\n";
    assert!(blocks(source, Gap::Any).is_empty());
}

#[test]
fn comment_markers_in_strings_are_not_comments() {
    let source = "let s = \"// not a comment\";\nlet t = \"/* not one */\";\n";
    assert!(blocks(source, Gap::Any).is_empty());
}

#[test]
fn a_blank_line_inside_a_block_comment_counts() {
    let source = "/* one\n\n   two */\n";
    let block = only(source, Gap::Any);
    assert_eq!(
        block,
        expect_block(1, 3, 3, byte_len("/* one\n\n   two */")),
        "the blank line is comment, the gap is not"
    );
}

#[test]
fn a_blank_line_between_nodes_does_not_count_as_comment() {
    let block = only("// one\n\n// two\n", Gap::Any);
    assert_eq!(
        block,
        expect_block(1, 3, 2, byte_len("// one") + byte_len("// two")),
        "start and end span the gap, lines and bytes do not"
    );
}

#[test]
fn gap_zero_splits_at_the_first_blank_line() {
    let found = blocks("// one\n\n// two\n", Gap::Max(0));
    assert_eq!(found.len(), 2);
    assert_eq!(found[0], expect_block(1, 1, 1, byte_len("// one")));
    assert_eq!(found[1], expect_block(3, 3, 1, byte_len("// two")));
}

#[test]
fn gap_one_allows_one_blank_line() {
    assert_eq!(blocks("// one\n\n// two\n", Gap::Max(1)).len(), 1);
}

#[test]
fn gap_n_allows_at_most_n_blank_lines() {
    let source = "// one\n\n\n// two\n";
    assert_eq!(blocks(source, Gap::Max(1)).len(), 2);
    assert_eq!(blocks(source, Gap::Max(2)).len(), 1);
}

#[test]
fn a_trailing_comment_between_blocks_does_not_bridge_them() {
    let found = blocks("// one\nint x = 1; // trailing\n// two\n", Gap::Any);
    assert_eq!(found.len(), 2, "{found:?}");
    assert_eq!(found[0].start, 1);
    assert_eq!(found[1].start, 3);
}

#[test]
fn gap_any_has_no_upper_bound() {
    assert_eq!(blocks("// one\n\n\n\n// two\n", Gap::Any).len(), 1);
}

#[test]
fn whitespace_only_lines_are_blank_gaps() {
    assert_eq!(blocks("// one\n   \n// two\n", Gap::Max(0)).len(), 2);
    assert_eq!(blocks("// one\n   \n// two\n", Gap::Any).len(), 1);
}

#[test]
fn a_trailing_block_comment_contributes_its_continuation_lines() {
    let source = "int x; /* note\nmore */\n";
    let block = only(source, Gap::Any);
    assert_eq!(
        block,
        expect_block(2, 2, 1, byte_len("/* note\nmore */")),
        "the code-sharing first line is not comment"
    );
}

#[test]
fn code_after_a_block_comment_does_not_count_its_line() {
    let block = only("/* one */ int x;\n// two\n", Gap::Any);
    assert_eq!(block, expect_block(2, 2, 1, byte_len("// two")));
}

#[test]
fn several_nodes_on_one_line_share_a_line_and_sum_their_bytes() {
    let block = only("/* one */ /* two */\n", Gap::Any);
    assert_eq!(
        block,
        expect_block(1, 1, 1, byte_len("/* one */") + byte_len("/* two */"))
    );
}

#[test]
fn bytes_are_utf8_bytes_not_characters() {
    let source = "// héllo\n";
    let block = only(source, Gap::Any);
    assert_eq!(block.bytes, byte_len("// héllo"));
    assert_ne!(
        block.bytes,
        u64::try_from("// héllo".chars().count()).expect("chars")
    );
}

#[test]
fn explicit_display_names_map_to_their_grammar() {
    let cases = [
        ("C#", SupportLang::CSharp),
        ("C++", SupportLang::Cpp),
        ("C Header", SupportLang::C),
        ("C++ Header", SupportLang::Cpp),
        ("JSX", SupportLang::JavaScript),
        ("TSX", SupportLang::Tsx),
    ];
    for (name, expected) in cases {
        assert_eq!(grammar_for(name), Some(expected), "{name}");
    }
}

#[test]
fn tokei_names_that_round_trip_through_aliases_map() {
    let cases = [
        ("BASH", SupportLang::Bash),
        ("C", SupportLang::C),
        ("CSS", SupportLang::Css),
        ("Dart", SupportLang::Dart),
        ("Elixir", SupportLang::Elixir),
        ("Go", SupportLang::Go),
        ("Haskell", SupportLang::Haskell),
        ("HCL", SupportLang::Hcl),
        ("HTML", SupportLang::Html),
        ("Java", SupportLang::Java),
        ("JavaScript", SupportLang::JavaScript),
        ("Kotlin", SupportLang::Kotlin),
        ("Lua", SupportLang::Lua),
        ("Nix", SupportLang::Nix),
        ("PHP", SupportLang::Php),
        ("Python", SupportLang::Python),
        ("Ruby", SupportLang::Ruby),
        ("Rust", SupportLang::Rust),
        ("Scala", SupportLang::Scala),
        ("Solidity", SupportLang::Solidity),
        ("Swift", SupportLang::Swift),
        ("TypeScript", SupportLang::TypeScript),
        ("YAML", SupportLang::Yaml),
        ("Zig", SupportLang::Zig),
    ];
    for (name, expected) in cases {
        assert_eq!(grammar_for(name), Some(expected), "{name}");
    }
}

#[test]
fn grammars_without_comment_nodes_are_not_capable() {
    for name in ["JSON", "Markdown", "Plain Text", "Hare"] {
        assert_eq!(grammar_for(name), None, "{name}");
    }
}

#[test]
fn the_unsupported_language_error_names_language_and_scope() {
    let err = require("JSON", "limits.JSON.comment").expect_err("JSON has no comments");
    let message = err.to_string();
    assert!(message.contains("JSON"), "{message}");
    assert!(message.contains("limits.JSON.comment"), "{message}");
}

#[test]
fn extract_reads_a_file() {
    let dir = tempfile::tempdir().expect("tempdir");
    let path = dir.path().join("hello.rs");
    std::fs::write(&path, "// one\nfn main() {}\n").expect("write");
    let found = extract(&path, "Rust", Gap::Any).expect("extract");
    assert_eq!(found, vec![expect_block(1, 1, 1, byte_len("// one"))]);
}

#[test]
fn invalid_utf8_names_the_file() {
    let dir = tempfile::tempdir().expect("tempdir");
    let path = dir.path().join("bad.rs");
    std::fs::write(&path, [0xFF, 0xFE]).expect("write");
    let err = extract(Path::new(&path), "Rust", Gap::Any).expect_err("not UTF-8");
    assert!(err.to_string().contains("bad.rs"), "{err}");
}

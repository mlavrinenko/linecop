use std::path::{Path, PathBuf};

use anyhow::{Context as _, Result};
use tokei::{CodeStats, LanguageType, Languages};

use crate::config::Config;

/// Line-count statistics for a single file.
#[derive(Debug, Clone)]
pub struct FileStats {
    /// Path to the file.
    pub path: PathBuf,
    /// Tokei language name (e.g. "Rust").
    pub language: String,
    /// Total lines (code + comments + blanks), including nested blobs.
    pub total: u64,
    /// Code lines only, including nested blobs.
    pub code: u64,
    /// Comment lines only, including nested blobs.
    pub comments: u64,
    /// Blank lines only, including nested blobs; read by the counter tests.
    #[allow(dead_code)]
    pub blanks: u64,
    /// File size in bytes.
    pub bytes: u64,
}

/// VCS metadata directories, skipped whenever hidden scanning is enabled —
/// a line limit over packfiles and object stores is never what was meant.
const VCS_DIRS: [&str; 4] = [".git", ".hg", ".svn", ".jj"];

/// Recursively sums code stats including nested language blobs.
fn summarise(stats: &CodeStats) -> (u64, u64, u64) {
    let mut code = stats.code as u64;
    let mut comments = stats.comments as u64;
    let mut blanks = stats.blanks as u64;
    for child in stats.blobs.values() {
        let (cc, cm, bl) = summarise(child);
        code += cc;
        comments += cm;
        blanks += bl;
    }
    (code, comments, blanks)
}

/// Counts an in-memory `source` as `language`, keeping `path` for the report.
#[must_use]
pub fn stats_from_source(path: &Path, language: LanguageType, source: &[u8]) -> FileStats {
    let stats = language.parse_from_slice(source, &tokei::Config::default());
    let (code, comments, blanks) = summarise(&stats);
    FileStats {
        path: path.to_path_buf(),
        language: language.name().to_owned(),
        total: code + comments + blanks,
        code,
        comments,
        blanks,
        bytes: u64::try_from(source.len()).unwrap_or(u64::MAX),
    }
}

/// Counts lines for every file under `root` that the ignore rules keep.
///
/// # Errors
/// Fails on a file that cannot be stat-ed.
pub fn count(root: &Path, config: &Config) -> Result<Vec<FileStats>> {
    let tokei_config = tokei::Config {
        hidden: Some(config.hidden),
        ..tokei::Config::default()
    };

    let exclude_dirs: &[&str] = if config.hidden { &VCS_DIRS } else { &[] };

    let mut languages = Languages::new();
    languages.get_statistics(&[root], exclude_dirs, &tokei_config);

    let mut results = Vec::new();
    for (lang_type, language) in &languages {
        for report in &language.reports {
            let (code, comments, blanks) = summarise(&report.stats);
            let bytes = std::fs::metadata(&report.name)
                .with_context(|| format!("failed to stat {}", report.name.display()))?
                .len();
            results.push(FileStats {
                path: report.name.clone(),
                language: lang_type.name().to_owned(),
                total: code + comments + blanks,
                code,
                comments,
                blanks,
                bytes,
            });
        }
    }

    results.sort_by(|aa, bb| aa.path.cmp(&bb.path));
    Ok(results)
}

#[cfg(test)]
#[allow(clippy::indexing_slicing)]
mod tests {
    use super::count;
    use crate::test_helpers::config;
    use std::io::Write;

    #[test]
    fn count_rust_files() {
        let dir = tempfile::tempdir().expect("tempdir");
        let rs_path = dir.path().join("hello.rs");
        let mut file = std::fs::File::create(&rs_path).expect("create");
        writeln!(file, "fn main() {{").expect("write");
        writeln!(file, "    println!(\"hello\");").expect("write");
        writeln!(file, "}}").expect("write");

        let stats = count(dir.path(), &config("version: 1\n")).expect("count");

        assert_eq!(stats.len(), 1);
        assert_eq!(stats[0].language, "Rust");
        assert_eq!(stats[0].total, 3);
        assert_eq!(stats[0].code, 3);
        let expected = std::fs::metadata(&rs_path).expect("stat").len();
        assert_eq!(stats[0].bytes, expected);
    }

    #[test]
    fn count_empty_directory() {
        let dir = tempfile::tempdir().expect("tempdir");
        let stats = count(dir.path(), &config("version: 1\n")).expect("count");
        assert!(stats.is_empty());
    }

    #[test]
    fn count_with_comments_and_blanks() {
        let dir = tempfile::tempdir().expect("tempdir");
        let rs_path = dir.path().join("test.rs");
        let mut file = std::fs::File::create(&rs_path).expect("create");
        writeln!(file, "// a comment").expect("write");
        writeln!(file).expect("write");
        writeln!(file, "fn main() {{}}").expect("write");

        let stats = count(dir.path(), &config("version: 1\n")).expect("count");

        assert_eq!(stats.len(), 1);
        assert_eq!(stats[0].comments, 1);
        assert_eq!(stats[0].blanks, 1);
        assert_eq!(stats[0].code, 1);
        assert_eq!(stats[0].total, 3);
    }

    #[test]
    fn counts_every_language() {
        let dir = tempfile::tempdir().expect("tempdir");
        let py_path = dir.path().join("hello.py");
        let mut file = std::fs::File::create(&py_path).expect("create");
        writeln!(file, "print('hello')").expect("write");

        let stats = count(dir.path(), &config("version: 1\n")).expect("count");
        assert_eq!(stats.len(), 1);
        assert_eq!(stats[0].language, "Python");
    }

    #[test]
    fn hidden_dirs_skipped_by_default() {
        let dir = tempfile::tempdir().expect("tempdir");
        std::fs::create_dir_all(dir.path().join(".just/scripts")).expect("mkdir");
        let rs_path = dir.path().join(".just/scripts/build.rs");
        std::fs::write(&rs_path, "fn build() {}\n").expect("write");

        let stats = count(dir.path(), &config("version: 1\n")).expect("count");
        assert!(stats.is_empty(), "dot-directories are invisible by default");
    }

    #[test]
    fn hidden_scans_dot_dirs() {
        let dir = tempfile::tempdir().expect("tempdir");
        std::fs::create_dir_all(dir.path().join(".just/scripts")).expect("mkdir");
        let rs_path = dir.path().join(".just/scripts/build.rs");
        std::fs::write(&rs_path, "fn build() {}\n").expect("write");

        let mut cfg = config("version: 1\n");
        cfg.hidden = true;
        let stats = count(dir.path(), &cfg).expect("count");

        assert_eq!(stats.len(), 1);
        assert!(stats[0].path.ends_with(".just/scripts/build.rs"));
    }

    #[test]
    fn hidden_scans_dot_files() {
        let dir = tempfile::tempdir().expect("tempdir");
        std::fs::write(dir.path().join(".hidden.rs"), "fn hide() {}\n").expect("write");

        let mut cfg = config("version: 1\n");
        cfg.hidden = true;
        let stats = count(dir.path(), &cfg).expect("count");
        assert_eq!(stats.len(), 1);
    }

    #[test]
    fn hidden_still_skips_vcs_dirs() {
        let dir = tempfile::tempdir().expect("tempdir");
        std::fs::create_dir_all(dir.path().join(".git/hooks")).expect("mkdir");
        std::fs::write(dir.path().join(".git/hooks/pre-commit.rs"), "fn ok() {}\n").expect("write");
        std::fs::create_dir_all(dir.path().join(".jj")).expect("mkdir");
        std::fs::write(dir.path().join(".jj/op.rs"), "fn op() {}\n").expect("write");

        let mut cfg = config("version: 1\n");
        cfg.hidden = true;
        let stats = count(dir.path(), &cfg).expect("count");
        assert!(stats.is_empty(), "VCS metadata stays out of the scan");
    }

    #[test]
    fn hidden_respects_ignore_files() {
        let dir = tempfile::tempdir().expect("tempdir");
        std::fs::write(dir.path().join(".ignore"), ".direnv/\n").expect("write");
        std::fs::create_dir_all(dir.path().join(".direnv")).expect("mkdir");
        std::fs::write(dir.path().join(".direnv/gen.rs"), "fn gen() {}\n").expect("write");

        let mut cfg = config("version: 1\n");
        cfg.hidden = true;
        let stats = count(dir.path(), &cfg).expect("count");
        assert!(stats.is_empty(), "ignored dot-dirs stay skipped");
    }

    /// tokei counts a blank line inside a block comment as a comment, a
    /// trailing comment after code as code, and the code-sharing first line of
    /// a trailing block comment as code while its continuation lines count.
    #[test]
    fn comments_follow_tokei_line_rules() {
        let dir = tempfile::tempdir().expect("tempdir");
        let source = "/* head\n\n*/\nint x; /* note\nmore */\nint y; // tail\n";
        std::fs::write(dir.path().join("notes.c"), source).expect("write");

        let stats = count(dir.path(), &config("version: 1\n")).expect("count");

        assert_eq!(stats.len(), 1);
        assert_eq!(stats[0].code, 2);
        assert_eq!(stats[0].comments, 4);
        assert_eq!(stats[0].total, 6);
    }
}

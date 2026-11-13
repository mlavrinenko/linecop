//! Effective caps and override matching for one file.

use std::path::{Path, PathBuf};

use ignore::gitignore::Gitignore;

use crate::config::{Cap, Config, compile_pattern};
use crate::counter::FileStats;

/// A compiled override rule ready for matching.
pub(super) struct CompiledOverride {
    matcher: Gitignore,
    file: Cap,
    comment: Option<Cap>,
    comments: Option<Cap>,
    exclude: bool,
}

impl CompiledOverride {
    pub(super) fn compile_all(config: &Config) -> Vec<Self> {
        config
            .overrides
            .iter()
            .filter_map(|ovr| {
                compile_pattern(&ovr.pattern).ok().map(|matcher| Self {
                    matcher,
                    file: ovr.file_cap(),
                    comment: ovr.comment,
                    comments: ovr.comments,
                    exclude: ovr.exclude,
                })
            })
            .collect()
    }

    fn matches(&self, path: &Path) -> bool {
        self.matcher
            .matched_path_or_any_parents(path, false)
            .is_ignore()
    }
}

/// The caps a file is held to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct Caps {
    pub(super) lines: Option<u64>,
    pub(super) bytes: Option<u64>,
    pub(super) comment: Option<Cap>,
    pub(super) comments: Option<Cap>,
}

/// The path override patterns see: relative to the config's `root`.
/// `None` for a file outside it, which no override reaches, as a
/// `.gitignore` never reaches outside its own directory. Without a config
/// file, the path as scanned.
fn match_path(path: &Path, base: Option<&Path>) -> Option<PathBuf> {
    let Some(base) = base else {
        return path.is_relative().then(|| path.to_path_buf());
    };
    let canonical = path.canonicalize().ok()?;
    canonical.strip_prefix(base).ok().map(Path::to_path_buf)
}

/// Finds the caps for a file, or `None` when it is excluded. The first
/// matching override wins; a cap it leaves unset falls back to the language's
/// cap for that scope.
pub(super) fn effective_caps(
    file: &FileStats,
    config: &Config,
    compiled: &[CompiledOverride],
) -> Option<Caps> {
    let base = config.base_file_cap(&file.language);
    let language_caps = config.limits.get(&file.language);
    let language_comment = language_caps.and_then(|caps| caps.comment);
    let language_comments = language_caps.and_then(|caps| caps.comments);
    let path = match_path(&file.path, config.base_dir.as_deref());
    let matched = path.and_then(|path| compiled.iter().find(|ovr| ovr.matches(&path)));
    match matched {
        Some(ovr) if ovr.exclude => None,
        Some(ovr) => {
            let file = ovr.file.overlay(base);
            Some(Caps {
                lines: file.lines,
                bytes: file.bytes,
                comment: match ovr.comment {
                    Some(cap) => Some(cap.overlay(language_comment.unwrap_or_default())),
                    None => language_comment,
                },
                comments: ovr.comments.or(language_comments),
            })
        }
        None => Some(Caps {
            lines: base.lines,
            bytes: base.bytes,
            comment: language_comment,
            comments: language_comments,
        }),
    }
}

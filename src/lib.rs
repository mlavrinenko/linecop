pub mod checker;
pub mod comment;
pub mod config;
pub mod counter;
pub mod discovery;
mod explain;
pub mod init;
pub mod report;
pub mod schema;

#[cfg(test)]
pub(crate) mod test_helpers;

use std::io::Write;
use std::path::{Component, Path, PathBuf};

use anyhow::{Context as _, Result, bail};

use crate::report::Format;

/// Options controlling a linecop run.
#[allow(clippy::struct_excessive_bools)]
pub struct RunOptions<'a> {
    /// Explicit config path (from `--config`). When `None`, config is discovered automatically.
    pub config_path: Option<&'a Path>,
    /// How far config discovery walks up (from `--config-search`).
    pub config_search: discovery::ConfigSearch,
    /// Suppress all stdout output.
    pub quiet: bool,
    /// Output format.
    pub format: Format,
    /// Suppress the warning printed when no config file is found.
    pub no_config_warning: bool,
    /// CLI `--limit` values, appended as rules after the config's.
    pub limits: &'a [config::Limit],
    /// CLI `--ignore` patterns, appended after the config's rules.
    pub ignores: &'a [String],
    /// CLI `--count` override; `None` keeps the config's mode.
    pub count: Option<config::Count>,
    /// Skip config discovery and start from the built-in 500-line default.
    pub no_config: bool,
    /// Baseline percentage (1-100). Files at or above this percentage of their
    /// limit are reported. Default: 100 (only files strictly over the limit).
    pub baseline: u8,
    /// Show only the N files with the least headroom, worst gauge first. The
    /// baseline still decides the exit code.
    pub top: Option<usize>,
    /// Scan dot-prefixed files and directories, overriding `hidden` from the
    /// config when set.
    pub hidden: bool,
}

/// Runs the check pipeline over `path`, else the config's `root`, else `.`;
/// `true` means violations, while an error means the check never ran.
/// # Errors
/// Fails if the path is missing, or loading, counting or output fails.
pub fn run(path: Option<&Path>, opts: &RunOptions<'_>) -> Result<bool> {
    let start = path.unwrap_or_else(|| Path::new("."));
    if !start.exists() {
        bail!("scan path does not exist: {}", start.display());
    }

    let cfg = load_config(start, opts)?;
    let cwd = std::env::current_dir()?;

    let scan = match (path, &cfg.root, &cfg.base_dir) {
        (None, Some(_), Some(root)) => relative_to(root, &std::fs::canonicalize(&cwd)?),
        _ => start.to_path_buf(),
    };
    let files = counter::count(&scan, &cfg)?;
    let resolver = config::Resolver::new(&cfg)?;
    let report = checker::check(&files, &resolver, opts.baseline)?;
    let violated = report.has_breaches();

    if !opts.quiet {
        let mut stdout = anstream::stdout().lock();
        report::print(&mut stdout, &report, opts.format, opts.top)?;
    }

    Ok(violated)
}

/// Loads the config for `start`, applies CLI overrides, and warns when none is found.
fn load_config(start: &Path, opts: &RunOptions<'_>) -> Result<config::Config> {
    let start_abs = std::path::absolute(start)?;
    let cwd = std::env::current_dir()?;

    if opts.no_config && opts.config_path.is_some() {
        bail!("`--config` and `--no-config` cannot be used together");
    }

    let mut cfg = if opts.no_config {
        fallback(start)?
    } else if let Some(explicit) = opts.config_path {
        if explicit == Path::new("-") {
            config::load_stdin()?
        } else {
            config::load(explicit)?
        }
    } else if let Some(found) = discovery::find_config(&start_abs, &cwd, opts.config_search) {
        config::load(&found)?
    } else {
        if !opts.quiet && !opts.no_config_warning {
            let mut stderr = anstream::stderr().lock();
            writeln!(
                stderr,
                "warning: no .linecop.yaml or .config/linecop.yaml found, using default limit of {} lines for all files",
                config::DEFAULT_LIMIT
            )?;
        }
        fallback(start)?
    };

    if let Some(count) = opts.count {
        cfg.count = count;
    }
    cfg.hidden |= opts.hidden;
    config::apply_cli(&mut cfg, opts.limits, opts.ignores)?;
    Ok(cfg)
}

/// Explains how one file's caps resolve.
///
/// # Errors
/// Fails when the path is missing, unscannable, or the config is invalid.
pub fn explain(path: &Path, opts: &RunOptions<'_>) -> Result<String> {
    if !path.exists() {
        bail!("path does not exist: {}", path.display());
    }
    if path.is_dir() {
        bail!(
            "{} is a directory; `explain` takes one file",
            path.display()
        );
    }
    let cfg = load_config(path, opts)?;
    let files = counter::count(path, &cfg)?;
    let Some(file) = files.first() else {
        bail!(
            "{} is not scanned: {}",
            path.display(),
            unscanned_reason(path)?
        );
    };
    let resolver = config::Resolver::new(&cfg)?;
    let explanation = resolver.explain(&file.path, &file.language);
    Ok(explain::render(&file.path, &file.language, &explanation))
}

/// Checks one in-memory buffer against `config` without reading the filesystem;
/// `path` selects rules but need not exist, and `language` overrides detection.
/// # Errors
/// Fails without a language, or when a comment cap needs non-UTF-8 text.
pub fn check_content(
    path: &Path,
    source: &[u8],
    config: &config::Config,
    language: Option<&str>,
    baseline: u8,
) -> Result<checker::CheckReport> {
    let language = config::language_for(path, source, language)?;
    let file = counter::stats_from_source(path, language, source);
    let resolver = config::Resolver::new(config)?;
    checker::check_source(&file, source, &resolver, baseline)
}

/// The built-in config, with CLI patterns matched from the scan root.
fn fallback(start: &Path) -> Result<config::Config> {
    let mut config = config::Config::fallback();
    let root = std::fs::canonicalize(start)?;
    let dir = if root.is_file() {
        root.parent()
            .map_or_else(|| root.clone(), Path::to_path_buf)
    } else {
        root
    };
    config.base_dir = Some(dir);
    Ok(config)
}

/// Why the scan skipped a file that exists.
fn unscanned_reason(path: &Path) -> Result<String> {
    let source =
        std::fs::read(path).with_context(|| format!("failed to read {}", path.display()))?;
    if config::language_for(path, &source, None).is_err() {
        return Ok("no language is detected from its extension or shebang".to_owned());
    }
    Ok("linecop has no counter for it".to_owned())
}

/// `target` as a path from `base`, both canonical, so a scan of the config's
/// `root` prints paths the way a scan of the same path typed in `base` would:
/// `.` for `base` itself, `src` below it, `..` above it. `target` unchanged
/// when the two share no root, as on two Windows drives.
fn relative_to(target: &Path, base: &Path) -> PathBuf {
    let shared = target
        .components()
        .zip(base.components())
        .take_while(|(aa, bb)| aa == bb)
        .count();
    if shared == 0 {
        return target.to_path_buf();
    }
    let mut rel: PathBuf = base
        .components()
        .skip(shared)
        .map(|_| Component::ParentDir)
        .collect();
    rel.extend(target.components().skip(shared));
    if rel.as_os_str().is_empty() {
        PathBuf::from(".")
    } else {
        rel
    }
}

#[cfg(test)]
mod tests {
    use super::{RunOptions, relative_to, run};
    use crate::report::Format;
    use std::io::Write;
    use std::path::Path;

    fn opts_with_config(path: &Path) -> RunOptions<'_> {
        RunOptions {
            config_path: Some(path),
            config_search: crate::discovery::ConfigSearch::default(),
            quiet: true,
            format: Format::Text,
            no_config_warning: true,
            baseline: 100,
            top: None,
            hidden: false,
            limits: &[],
            ignores: &[],
            count: None,
            no_config: false,
        }
    }

    #[test]
    fn run_with_valid_config_no_violations() {
        let dir = tempfile::tempdir().expect("tempdir");

        let rs_path = dir.path().join("hello.rs");
        let mut file = std::fs::File::create(&rs_path).expect("create");
        writeln!(file, "fn main() {{}}").expect("write");

        let cfg_path = dir.path().join(".linecop.yaml");
        let mut cfg_file = std::fs::File::create(&cfg_path).expect("create");
        writeln!(cfg_file, "version: 1").expect("write");

        let has_violations = run(Some(dir.path()), &opts_with_config(&cfg_path)).expect("run");
        assert!(!has_violations);
    }

    #[test]
    fn run_with_violations() {
        let dir = tempfile::tempdir().expect("tempdir");

        let rs_path = dir.path().join("big.rs");
        let mut file = std::fs::File::create(&rs_path).expect("create");
        for ii in 0..5 {
            writeln!(file, "fn f{ii}() {{}}").expect("write");
        }

        let cfg_path = dir.path().join(".linecop.yaml");
        let mut cfg_file = std::fs::File::create(&cfg_path).expect("create");
        write!(cfg_file, "version: 1\ndefault: 3\n").expect("write");

        let has_violations = run(Some(dir.path()), &opts_with_config(&cfg_path)).expect("run");
        assert!(has_violations);
    }

    #[test]
    fn run_missing_explicit_config() {
        let dir = tempfile::tempdir().expect("tempdir");
        let cfg_path = dir.path().join(".linecop.yaml");
        let result = run(Some(dir.path()), &opts_with_config(&cfg_path));
        assert!(result.is_err());
    }

    #[test]
    fn run_no_config_uses_fallback() {
        let dir = tempfile::tempdir().expect("tempdir");

        // Small file — should pass with 500-line default
        let rs_path = dir.path().join("hello.rs");
        let mut file = std::fs::File::create(&rs_path).expect("create");
        writeln!(file, "fn main() {{}}").expect("write");

        let opts = RunOptions {
            config_path: None,
            config_search: crate::discovery::ConfigSearch::default(),
            quiet: true,
            format: Format::Text,
            no_config_warning: true,
            baseline: 100,
            top: None,
            hidden: false,
            limits: &[],
            ignores: &[],
            count: None,
            no_config: false,
        };
        let has_violations = run(Some(dir.path()), &opts).expect("run");
        assert!(!has_violations);
    }

    #[test]
    fn run_nonexistent_root_path() {
        let opts = RunOptions {
            config_path: None,
            config_search: crate::discovery::ConfigSearch::default(),
            quiet: true,
            format: Format::Text,
            no_config_warning: true,
            baseline: 100,
            top: None,
            hidden: false,
            limits: &[],
            ignores: &[],
            count: None,
            no_config: false,
        };
        let result = run(Some(Path::new("/nonexistent/path")), &opts);
        let err = result.expect_err("should fail for nonexistent path");
        assert!(err.to_string().contains("scan path does not exist"));
    }

    #[test]
    fn hidden_option_overrides_config() {
        let dir = tempfile::tempdir().expect("tempdir");
        std::fs::create_dir_all(dir.path().join(".just")).expect("mkdir");

        let rs_path = dir.path().join(".just/big.rs");
        let mut file = std::fs::File::create(&rs_path).expect("create");
        for ii in 0..5 {
            writeln!(file, "fn f{ii}() {{}}").expect("write");
        }

        let cfg_path = dir.path().join(".linecop.yaml");
        let mut cfg_file = std::fs::File::create(&cfg_path).expect("create");
        write!(cfg_file, "version: 1\ndefault: 3\n").expect("write");

        assert!(
            !run(Some(dir.path()), &opts_with_config(&cfg_path)).expect("run"),
            "config alone leaves the dot-directory unscanned"
        );

        let opts = RunOptions {
            hidden: true,
            ..opts_with_config(&cfg_path)
        };
        assert!(
            run(Some(dir.path()), &opts).expect("run"),
            "--hidden reaches it"
        );
    }

    #[test]
    fn run_with_baseline() {
        let dir = tempfile::tempdir().expect("tempdir");

        let rs_path = dir.path().join("near.rs");
        let mut file = std::fs::File::create(&rs_path).expect("create");
        for ii in 0..4 {
            writeln!(file, "fn f{ii}() {{}}").expect("write");
        }

        let cfg_path = dir.path().join(".linecop.yaml");
        let mut cfg_file = std::fs::File::create(&cfg_path).expect("create");
        write!(cfg_file, "version: 1\ndefault: 5\n").expect("write");

        let opts = RunOptions {
            config_path: Some(&cfg_path),
            config_search: crate::discovery::ConfigSearch::default(),
            quiet: true,
            format: Format::Text,
            no_config_warning: true,
            baseline: 80,
            top: None,
            hidden: false,
            limits: &[],
            ignores: &[],
            count: None,
            no_config: false,
        };
        let has_violations = run(Some(dir.path()), &opts).expect("run");
        assert!(has_violations, "4 lines >= 80% of 5 = 4");
    }

    #[test]
    fn relative_to_names_the_way_from_base() {
        let rel = |target: &str, base: &str| relative_to(Path::new(target), Path::new(base));
        assert_eq!(rel("/repo", "/repo"), Path::new("."));
        assert_eq!(rel("/repo/src", "/repo"), Path::new("src"));
        assert_eq!(rel("/repo", "/repo/docs/deep"), Path::new("../.."));
        assert_eq!(rel("/repo/src", "/repo/docs"), Path::new("../src"));
    }
}

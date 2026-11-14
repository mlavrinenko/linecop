use crate::common::{linecop, write_config};
use predicates::prelude::predicate;

// --- Subcommands ---

#[test]
fn schema_subcommand_outputs_json_schema() {
    let assert = linecop().arg("schema").assert().success();
    let value: serde_json::Value =
        serde_json::from_slice(&assert.get_output().stdout).expect("schema json");
    let properties = value.get("properties").expect("properties");
    for name in [
        "version",
        "count",
        "default",
        "restrictions",
        "groups",
        "rules",
        "scopes",
        "root",
        "hidden",
    ] {
        assert!(properties.get(name).is_some(), "{name} property");
    }
    for name in ["limits", "overrides", "count_mode", "include_hidden"] {
        assert!(properties.get(name).is_none(), "{name} is gone");
    }
    assert_eq!(
        properties
            .pointer("/version/const")
            .and_then(serde_json::Value::as_u64),
        Some(1)
    );
    let where_description = value
        .pointer("/$defs/Rule/properties/where/description")
        .and_then(serde_json::Value::as_str)
        .expect("where description");
    assert!(where_description.contains("languages."));
}

#[test]
fn config_resolved_relative_to_path() {
    let dir = tempfile::tempdir().expect("tempdir");
    // Place config inside the scan directory, not CWD
    write_config(dir.path(), "version: 1\ndefault: 500\n");

    let rs_path = dir.path().join("hello.rs");
    std::fs::write(&rs_path, "fn main() {}\n").expect("write");

    // Run without --config; it should find .linecop.yaml inside dir
    linecop()
        .arg(dir.path())
        .assert()
        .success()
        .stdout(predicate::str::contains("All files within size limits"));
}

#[test]
fn version_flag_shows_version() {
    linecop()
        .arg("--version")
        .assert()
        .success()
        .stdout(predicate::str::contains("linecop"));
}

// --- Init subcommand ---

#[test]
fn init_creates_config_file_with_schema() {
    let dir = tempfile::tempdir().expect("tempdir");

    linecop()
        .arg(dir.path())
        .arg("init")
        .assert()
        .success()
        .stdout(predicate::str::contains("Created"));

    let config_path = dir.path().join(".linecop.yaml");
    assert!(config_path.exists());
    let contents = std::fs::read_to_string(&config_path).expect("read");
    assert!(contents.starts_with("# yaml-language-server: $schema=https://"));
    let config: linecop::config::Config = serde_yml::from_str(&contents).expect("parse starter");
    linecop::config::validate(&config).expect("valid starter");
    assert_eq!(config.version, 1);
    assert!(matches!(
        config.default.get("file"),
        Some(linecop::config::CapValue::Limited(cap)) if cap.lines == Some(500)
    ));
}

#[test]
fn init_no_schema_omits_header() {
    let dir = tempfile::tempdir().expect("tempdir");

    linecop()
        .arg(dir.path())
        .arg("init")
        .arg("--no-schema")
        .assert()
        .success();

    let contents = std::fs::read_to_string(dir.path().join(".linecop.yaml")).expect("read");
    assert!(!contents.contains("yaml-language-server"));
    assert!(contents.starts_with("version: 1"));
}

#[test]
fn init_refuses_to_overwrite_existing() {
    let dir = tempfile::tempdir().expect("tempdir");
    write_config(dir.path(), "version: 1\ndefault: 100\n");

    linecop()
        .arg(dir.path())
        .arg("init")
        .assert()
        .code(2)
        .stderr(predicate::str::contains("already exists"));
}

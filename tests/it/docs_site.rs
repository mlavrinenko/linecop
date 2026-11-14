use std::collections::BTreeSet;
use std::fs;
use std::path::Path;

use serde_json::Value;

fn snapshot_name(line: &str) -> Option<&str> {
    line.strip_prefix("expect = ")
        .map(|value| value.trim().trim_matches('"'))
}

fn route_map() -> BTreeSet<(String, String)> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let text = fs::read_to_string(root.join("www/routes.json")).expect("read routes.json");
    let routes: Value = serde_json::from_str(&text).expect("parse routes.json");
    routes
        .as_object()
        .expect("routes.json is an object")
        .iter()
        .map(|(key, path)| {
            (
                key.clone(),
                path.as_str().expect("route path is a string").to_owned(),
            )
        })
        .collect()
}

#[test]
fn every_example_manifest_has_its_snapshots() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let examples = root.join("examples");
    let mut checked = 0;

    for entry in fs::read_dir(&examples).expect("read examples directory") {
        let entry = entry.expect("example entry");
        let directory = entry.path();
        if !directory.is_dir() {
            continue;
        }
        let manifest = directory.join(".expect.toml");
        if !manifest.is_file() {
            continue;
        }
        checked += 1;
        let text = fs::read_to_string(&manifest).expect("read example manifest");
        assert!(
            text.contains("[[case]]"),
            "{} has no [[case]]",
            manifest.display()
        );
        for name in text.lines().filter_map(snapshot_name) {
            let snapshot = directory.join(".expected").join(name);
            assert!(
                snapshot.is_file(),
                "{} is missing {}",
                manifest.display(),
                snapshot.display()
            );
            let size = fs::metadata(&snapshot).expect("stat snapshot").len();
            assert!(size > 0, "{} is empty", snapshot.display());
        }
    }

    assert!(checked >= 2, "expected at least two checked examples");
}

#[test]
fn every_route_has_a_page_and_every_page_has_a_route() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let routes = route_map();
    let paths: BTreeSet<&str> = routes.iter().map(|(_, path)| path.as_str()).collect();
    assert_eq!(paths.len(), routes.len(), "route paths are unique");

    for (key, path) in &routes {
        let expected_path = if key == "index" {
            "/".to_owned()
        } else {
            format!("/{key}/")
        };
        assert_eq!(path, &expected_path, "route path for {key}");

        let page = if path == "/" {
            "index.typ".to_owned()
        } else {
            format!("{key}.typ")
        };
        assert!(
            root.join("www/content").join(&page).is_file(),
            "missing page for {key}: {page}"
        );
    }

    let allowed: BTreeSet<String> = routes
        .iter()
        .map(|(key, _)| key.clone())
        .chain(["error".to_owned()])
        .collect();
    for entry in fs::read_dir(root.join("www/content")).expect("read content directory") {
        let entry = entry.expect("content entry");
        let name = entry
            .file_name()
            .into_string()
            .expect("utf-8 content filename");
        let Some(stem) = name.strip_suffix(".typ") else {
            continue;
        };
        assert!(
            allowed.contains(stem),
            "content page {name} has no route key"
        );
    }
}

#[test]
fn the_site_shell_mounts_pagefind_search() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));

    let layout =
        fs::read_to_string(root.join("www/templates/layout.typ")).expect("read the page layout");
    for needle in [
        "class: \"search\", id: \"search\"",
        "\"data-pagefind-body\": \"\"",
        "pagefind-ui.js",
    ] {
        assert!(layout.contains(needle), "layout lacks {needle}");
    }

    let helpers =
        fs::read_to_string(root.join("www/utils/site.typ")).expect("read the site helpers");
    assert_eq!(
        helpers.matches("\"data-pagefind-ignore\": \"\"").count(),
        3,
        "the rail, its toggle and the page nav stay out of the index"
    );

    let recipes = fs::read_to_string(root.join(".just/docs.just")).expect("read the docs recipes");
    assert!(
        recipes
            .matches("pagefind --site www/public/linecop --silent")
            .count()
            >= 2,
        "docs::build and docs::check index the built site"
    );
}

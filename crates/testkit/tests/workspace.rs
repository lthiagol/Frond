//! Workspace rules that would otherwise live only in AGENTS.md prose:
//! a dependency used by more than one crate is declared once in the root
//! `[workspace.dependencies]`, and `make smoke` runs every smoke suite.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

fn root() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .parent()
        .unwrap()
}

fn read(rel: &str) -> String {
    std::fs::read_to_string(root().join(rel)).unwrap_or_else(|e| panic!("{rel}: {e}"))
}

/// `(dependency name, line)` for every entry of the `[*dependencies]`
/// tables of one member manifest.
fn deps(manifest: &str) -> Vec<(String, String)> {
    let mut out = Vec::new();
    let mut in_deps = false;
    for line in manifest.lines() {
        let t = line.trim();
        if t.starts_with('[') {
            in_deps = t.ends_with("dependencies]") && !t.starts_with("[workspace");
            continue;
        }
        if !in_deps || t.is_empty() || t.starts_with('#') {
            continue;
        }
        if let Some((key, _)) = t.split_once('=') {
            let name = key.trim().trim_end_matches(".workspace").to_string();
            out.push((name, t.to_string()));
        }
    }
    out
}

#[test]
fn a_dependency_shared_by_two_crates_is_a_workspace_dependency() {
    let workspace = read("Cargo.toml");
    let mut users: BTreeMap<String, Vec<(String, String)>> = BTreeMap::new();
    for member in workspace
        .lines()
        .map(str::trim)
        .filter(|l| l.starts_with("\"crates/"))
    {
        let member = member.trim_matches(|c| c == '"' || c == ',');
        for (name, line) in deps(&read(&format!("{member}/Cargo.toml"))) {
            users
                .entry(name)
                .or_default()
                .push((member.to_string(), line));
        }
    }
    let mut bad = Vec::new();
    for (name, uses) in &users {
        let crates: BTreeSet<_> = uses.iter().map(|(c, _)| c).collect();
        if crates.len() < 2 {
            continue;
        }
        for (member, line) in uses {
            if !line.contains("workspace = true") {
                bad.push(format!("{member}: {name} ({line})"));
            }
        }
    }
    assert!(
        bad.is_empty(),
        "shared dependencies not taken from [workspace.dependencies]: {bad:#?}"
    );
}

#[test]
fn make_smoke_runs_every_smoke_suite() {
    let makefile = read("Makefile");
    let mut missing = Vec::new();
    for entry in std::fs::read_dir(root().join("crates/app/tests")).unwrap() {
        let name = entry.unwrap().file_name().into_string().unwrap();
        if !name.starts_with("smoke") {
            continue;
        }
        if let Some(stem) = name.strip_suffix(".rs") {
            if !makefile.contains(&format!("--test {stem} ")) {
                missing.push(stem.to_string());
            }
        }
    }
    assert!(
        missing.is_empty(),
        "smoke suites missing from `make smoke`: {missing:?}"
    );
}

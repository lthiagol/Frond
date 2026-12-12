//! The lists the docs enumerate, pinned to the code that owns them, so a
//! new theme key, config key, built-in theme or key binding cannot ship
//! with a stale SPEC.md, README.md or docs/COLORS.md (AGENTS.md: "a rule
//! that grows has to grow its enumeration too").

use crate::builtin_themes::BUILTIN_THEMES;
use crate::theme::Appearance;

const SPEC: &str = include_str!("../../../SPEC.md");
const README: &str = include_str!("../../../README.md");
const COLORS: &str = include_str!("../../../docs/COLORS.md");
const THEME_RS: &str = include_str!("theme.rs");
const CONFIG_RS: &str = include_str!("config.rs");

/// The field names of `struct <name> { ... }` in `source`, in order.
fn struct_fields(source: &str, name: &str) -> Vec<String> {
    let start = source
        .find(&format!("struct {name} {{"))
        .unwrap_or_else(|| panic!("struct {name} not found"));
    let body = &source[start..];
    let body = &body[body.find('{').unwrap() + 1..body.find("\n}").unwrap()];
    body.lines()
        .map(str::trim)
        .filter(|l| !l.starts_with("//") && !l.starts_with('#'))
        .filter_map(|l| l.strip_prefix("pub ").unwrap_or(l).split_once(':'))
        .map(|(field, _)| field.trim().to_string())
        .collect()
}

/// The `| \`key\` |` first cells of the table under `## The keys`.
fn colors_table_keys() -> Vec<String> {
    let section = COLORS.split("## The keys").nth(1).unwrap();
    let section = section.split("\n## ").next().unwrap();
    section
        .lines()
        .filter(|l| l.starts_with("| `"))
        .flat_map(|l| {
            let cell = l.split('|').nth(1).unwrap();
            cell.split('`')
                .skip(1)
                .step_by(2)
                .map(str::to_string)
                .collect::<Vec<_>>()
        })
        .collect()
}

/// The text of one `## <heading>` section of SPEC.md.
fn spec_section(heading: &str) -> &'static str {
    let start = SPEC
        .find(&format!("\n## {heading}"))
        .unwrap_or_else(|| panic!("SPEC.md has no section {heading}"));
    let rest = &SPEC[start + 1..];
    let end = rest[3..].find("\n## ").map_or(rest.len(), |i| i + 3);
    &rest[..end]
}

#[test]
fn every_ui_theme_key_is_documented_in_colors_and_spec() {
    let mut fields = struct_fields(THEME_RS, "UiTheme");
    fields.sort();
    let mut documented = colors_table_keys();
    documented.sort();
    documented.dedup();
    assert_eq!(
        documented, fields,
        "docs/COLORS.md `## The keys` vs UiTheme"
    );
    let spec = spec_section("Themes & configuration");
    for key in &fields {
        assert!(
            spec.contains(&format!("`{key}`")),
            "SPEC.md Themes & configuration does not list `{key}`"
        );
    }
}

#[test]
fn every_config_key_is_documented_in_spec_and_readme() {
    let spec = spec_section("Themes & configuration");
    let readme = README.split("## Configuration").nth(1).unwrap();
    for key in struct_fields(CONFIG_RS, "ConfigRaw") {
        if key == "unknown" {
            continue;
        }
        assert!(
            spec.contains(&format!("`{key}`")),
            "SPEC.md Themes & configuration does not list the config key `{key}`"
        );
        assert!(
            readme.contains(&format!("\n{key} = ")) || readme.contains(&format!("[{key}]")),
            "README.md Configuration block does not show the config key `{key}`"
        );
    }
}

#[test]
fn the_builtin_theme_count_and_light_list_match_the_docs() {
    let n = BUILTIN_THEMES.len();
    assert!(
        SPEC.contains(&format!("**{n} built-in themes**")),
        "SPEC.md"
    );
    assert!(README.contains(&format!("{n} built-ins")), "README.md");
    assert!(
        COLORS.contains(&format!("The {n} built-ins")),
        "docs/COLORS.md"
    );
    let light_line = COLORS
        .lines()
        .skip_while(|l| !l.contains("**Built-ins**"))
        .take(3)
        .collect::<Vec<_>>()
        .join(" ");
    let light_part = light_line.split("Light:").nth(1).unwrap();
    let light_part = light_part.split(". The rest").next().unwrap();
    let mut documented: Vec<&str> = light_part.split('`').skip(1).step_by(2).collect();
    documented.sort();
    let mut actual: Vec<&str> = BUILTIN_THEMES
        .iter()
        .filter(|t| t.appearance == Appearance::Light)
        .map(|t| t.name)
        .collect();
    actual.sort();
    assert_eq!(documented, actual, "docs/COLORS.md light built-ins");
}

/// Every backticked key in SPEC.md's main-view key table appears in the
/// help popup (its key column or its label), so a binding cannot be
/// documented in one and missing from the other.
#[test]
fn every_key_in_the_spec_table_is_in_the_help_popup() {
    let section = spec_section("Keybindings (v1)");
    // Whole tokens, so a one-letter key is not "found" inside a word.
    let help: std::collections::BTreeSet<String> = crate::ui::HELP_SECTIONS
        .iter()
        .flat_map(|(_, entries)| entries.iter())
        .flat_map(|(key, label)| [*key, *label])
        .flat_map(|text| {
            text.split(|c: char| c.is_whitespace() || matches!(c, '/' | ',' | '·'))
                .map(|t| t.replace(['–', '‒'], "-"))
                .collect::<Vec<_>>()
        })
        .collect();
    let mut missing = Vec::new();
    // Key rows start with a backticked key; the mouse rows ("Press / drag on the
    // `.base` table's scrollbar") name panes, not keys.
    for row in section.lines().filter(|l| l.starts_with("| `")) {
        // `1`–`9` is one key range, as the help popup writes it (`1-9`).
        let cell = row.split('|').nth(1).unwrap().replace("`–`", "-");
        for key in cell.split('`').skip(1).step_by(2) {
            let key = key.to_string();
            if !help.contains(key.as_str()) {
                missing.push(key);
            }
        }
    }
    assert!(
        missing.is_empty(),
        "keys in SPEC.md but not in the help popup: {missing:?}"
    );
}

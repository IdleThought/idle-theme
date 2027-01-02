//! Automated parity tests: manifest <-> root exports, manifest CSS classes, and TS export uniqueness.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};

use idle_theme_check::{canonical_components, render_ts_files};
use idle_theme_css::{BASE_BUNDLE_CSS, DEFINED_IT_CLASSES};
use syn::{Item, UseTree, Visibility};

fn workspace_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .unwrap_or_else(|_| PathBuf::from("../.."))
}

fn parse_rust_file(path: &Path) -> syn::File {
    let src = fs::read_to_string(path)
        .unwrap_or_else(|err| panic!("failed to read {}: {err}", path.display()));
    syn::parse_file(&src).unwrap_or_else(|err| panic!("failed to parse {}: {err}", path.display()))
}

fn is_component_attr(attr: &syn::Attribute) -> bool {
    attr.path()
        .segments
        .last()
        .is_some_and(|seg| seg.ident == "component")
}

fn is_public(vis: &Visibility) -> bool {
    matches!(vis, Visibility::Public(_))
}

fn collect_component_fns(file: &syn::File, out: &mut BTreeSet<String>) {
    for item in &file.items {
        if let Item::Fn(func) = item
            && is_public(&func.vis)
            && func.attrs.iter().any(is_component_attr)
        {
            let name = func.sig.ident.to_string();
            if name.starts_with("It") {
                out.insert(name);
            }
        }
    }
}

fn collect_use_leaf_names(tree: &UseTree, out: &mut BTreeSet<String>, glob_mods: &mut Vec<String>) {
    match tree {
        UseTree::Path(path) => match path.tree.as_ref() {
            UseTree::Glob(_) => glob_mods.push(path.ident.to_string()),
            other => collect_use_leaf_names(other, out, glob_mods),
        },
        UseTree::Name(name) => {
            out.insert(name.ident.to_string());
        }
        UseTree::Rename(rename) => {
            out.insert(rename.rename.to_string());
        }
        UseTree::Glob(_) => {}
        UseTree::Group(group) => {
            for item in &group.items {
                collect_use_leaf_names(item, out, glob_mods);
            }
        }
    }
}

fn collect_pub_use_symbols(file: &syn::File) -> (BTreeSet<String>, Vec<String>) {
    let mut names = BTreeSet::new();
    let mut glob_mods = Vec::new();
    for item in &file.items {
        if let Item::Use(item_use) = item
            && is_public(&item_use.vis)
        {
            collect_use_leaf_names(&item_use.tree, &mut names, &mut glob_mods);
        }
    }
    (names, glob_mods)
}

fn collect_all_defined_it_components(src_dir: &Path) -> BTreeSet<String> {
    let mut out = BTreeSet::new();
    for entry in walkdir::WalkDir::new(src_dir)
        .into_iter()
        .filter_map(Result::ok)
    {
        let path = entry.path();
        if path.extension().and_then(|s| s.to_str()) == Some("rs") {
            let parsed = parse_rust_file(path);
            collect_component_fns(&parsed, &mut out);
        }
    }
    out
}

fn collect_root_exported_it_components(dioxus_src: &Path) -> BTreeSet<String> {
    let all_components = collect_all_defined_it_components(dioxus_src);
    let lib_file = parse_rust_file(&dioxus_src.join("lib.rs"));
    let (mut exported, glob_mods) = collect_pub_use_symbols(&lib_file);

    for glob_mod in glob_mods {
        let mod_path = dioxus_src.join(&glob_mod).join("mod.rs");
        if mod_path.is_file() {
            let mod_file = parse_rust_file(&mod_path);
            let (mod_names, _) = collect_pub_use_symbols(&mod_file);
            exported.extend(mod_names);
        }
    }

    exported
        .into_iter()
        .filter(|sym| all_components.contains(sym))
        .collect()
}

#[test]
fn manifest_components_match_idle_theme_dioxus_root_exports_exactly() {
    let root = workspace_root();
    let dioxus_src = root.join("crates/idle-theme-dioxus/src");
    let root_exports = collect_root_exported_it_components(&dioxus_src);

    let specs = canonical_components();
    let mut manifest_ids = BTreeSet::new();
    let mut duplicates = Vec::new();
    for spec in &specs {
        if !manifest_ids.insert(spec.id.to_string()) {
            duplicates.push(spec.id);
        }
    }
    assert!(
        duplicates.is_empty(),
        "duplicate component IDs in canonical_components(): {duplicates:?}"
    );

    let missing_from_manifest: Vec<_> = root_exports.difference(&manifest_ids).cloned().collect();
    let stale_in_manifest: Vec<_> = manifest_ids.difference(&root_exports).cloned().collect();
    assert!(
        missing_from_manifest.is_empty() && stale_in_manifest.is_empty(),
        "manifest <-> idle-theme-dioxus root export mismatch:\n  missing from manifest: {missing_from_manifest:?}\n  stale in manifest: {stale_in_manifest:?}"
    );

    let defined_classes: BTreeSet<&str> = DEFINED_IT_CLASSES.iter().copied().collect();
    for spec in specs {
        if spec.id == "ItSmartContextMenuGuard" {
            continue;
        }
        assert!(
            !spec.css_classes.is_empty(),
            "component {} has empty css_classes",
            spec.id
        );
        for raw_cls in spec.css_classes {
            let cls = raw_cls.strip_prefix('.').unwrap_or(raw_cls);
            assert!(
                defined_classes.contains(cls),
                "component {} references undefined class '{raw_cls}'",
                spec.id
            );
            let needle = format!(".{cls}");
            assert!(
                BASE_BUNDLE_CSS.contains(&needle),
                "component {} class '{needle}' missing from BASE_BUNDLE_CSS",
                spec.id
            );
        }
    }
}

fn extract_ts_exported_name(trimmed: &str) -> Option<&str> {
    let rest = trimmed.strip_prefix("export ")?;
    let rest = rest.strip_prefix("declare ").unwrap_or(rest);
    let after_kw = [
        "async function ",
        "function ",
        "const ",
        "let ",
        "var ",
        "type ",
        "interface ",
        "class ",
        "enum ",
    ]
    .into_iter()
    .find_map(|kw| rest.strip_prefix(kw))?;
    let end = after_kw
        .find(|c: char| !(c.is_ascii_alphanumeric() || c == '_' || c == '$'))
        .unwrap_or(after_kw.len());
    (end > 0).then_some(&after_kw[..end])
}

#[test]
fn ts_bridge_exported_symbols_are_globally_unique() {
    let ts_files = render_ts_files(false);
    let mut seen: BTreeMap<String, Vec<String>> = BTreeMap::new();

    for (name, content) in &ts_files {
        if !name.ends_with(".ts") {
            continue;
        }
        for line in content.lines() {
            let trimmed = line.trim_start();
            if let Some(sym) = extract_ts_exported_name(trimmed) {
                seen.entry(sym.to_string()).or_default().push(name.clone());
            }
        }
    }

    let duplicates: Vec<_> = seen.iter().filter(|(_, files)| files.len() > 1).collect();
    assert!(
        duplicates.is_empty(),
        "duplicate exported TS symbols found: {duplicates:?}"
    );

    assert_eq!(
        seen.get("createItThemeToggle").map(Vec::as_slice),
        Some(&["primitives.ts".to_string()][..]),
        "createItThemeToggle must be exported solely from primitives.ts"
    );
    let theme_apply = ts_files.get("theme_apply.ts").expect("theme_apply.ts");
    assert!(
        !theme_apply.contains("createItThemeToggle")
            && !theme_apply.contains("updateItThemeToggle"),
        "theme_apply.ts must not contain duplicate theme toggle helpers"
    );
}

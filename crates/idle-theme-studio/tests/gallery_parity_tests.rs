//! Automated parity tests ensuring Studio Gallery covers every canonical manifest component.

use std::fs;
use std::path::PathBuf;

use dioxus::prelude::*;
use idle_theme_check::canonical_components;
use idle_theme_dioxus::ItThemeProvider;
use idle_theme_studio::views::gallery::{ComponentGalleryPanel, GalleryCategory, GalleryInit};
use idle_theme_studio::{StudioBootContext, StudioState};

fn workspace_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .unwrap_or_else(|_| PathBuf::from("../.."))
}

fn read_joined(paths: &[&str]) -> String {
    let root = workspace_root();
    let mut out = String::new();
    for rel in paths {
        let full = root.join(rel);
        let text = fs::read_to_string(&full)
            .unwrap_or_else(|err| panic!("failed to read {}: {err}", full.display()));
        out.push_str(&text);
        out.push('\n');
    }
    out
}

#[derive(Props, Clone, PartialEq)]
struct CategoryHarnessProps {
    category: GalleryCategory,
    table_empty: bool,
}

#[component]
fn CategoryHarness(props: CategoryHarnessProps) -> Element {
    let state = use_signal(|| StudioState::from_boot(StudioBootContext::default()));
    rsx! {
        ItThemeProvider {
            ComponentGalleryPanel {
                state,
                init: GalleryInit {
                    category: props.category,
                    modal_open: true,
                    confirm_modal_open: true,
                    drawer_open: true,
                    popover_open: true,
                    context_menu_open: true,
                    infotip_open: true,
                    tooltip_open: true,
                    table_expanded: true,
                    table_empty: props.table_empty,
                    ..GalleryInit::default()
                },
            }
        }
    }
}

fn render_category(category: GalleryCategory, table_empty: bool) -> String {
    let mut dom = VirtualDom::new_with_props(
        CategoryHarness,
        CategoryHarnessProps {
            category,
            table_empty,
        },
    );
    dom.rebuild_in_place();
    dioxus_ssr::render(&dom)
}

fn strip_style_blocks(html: &str) -> String {
    let mut out = String::with_capacity(html.len());
    let mut rest = html;
    while let Some(start) = rest.find("<style") {
        out.push_str(&rest[..start]);
        let after = &rest[start..];
        let Some(close_rel) = after.find("</style>") else {
            return out;
        };
        rest = &after[close_rel + "</style>".len()..];
    }
    out.push_str(rest);
    out
}

#[test]
fn gallery_categories_cover_every_manifest_component_with_matching_dom() {
    let mapping: &[(GalleryCategory, &str, &[&str])] = &[
        (
            GalleryCategory::AppShell,
            "App Shell",
            &["crates/idle-theme-studio/src/views/gallery_shell.rs"],
        ),
        (
            GalleryCategory::Containers,
            "Containers",
            &["crates/idle-theme-studio/src/views/gallery_containers.rs"],
        ),
        (
            GalleryCategory::Controls,
            "Actions & Controls",
            &[
                "crates/idle-theme-studio/src/views/gallery_controls.rs",
                "crates/idle-theme-studio/src/views/gallery_controls_forms.rs",
            ],
        ),
        (
            GalleryCategory::DataMedia,
            "Data & Media",
            &[
                "crates/idle-theme-studio/src/views/gallery_data.rs",
                "crates/idle-theme-studio/src/views/gallery_data_composable.rs",
            ],
        ),
        (
            GalleryCategory::Feedback,
            "Feedback & Overlays",
            &[
                "crates/idle-theme-studio/src/views/gallery_feedback.rs",
                "crates/idle-theme-studio/src/views/gallery_feedback_overlays.rs",
            ],
        ),
        (
            GalleryCategory::AgentWorkflows,
            "Agent & Workflows",
            &[
                "crates/idle-theme-studio/src/views/gallery_orchestration.rs",
                "crates/idle-theme-studio/src/views/gallery_orchestration_rich.rs",
                "crates/idle-theme-studio/src/views/gallery_orchestration_workspace.rs",
            ],
        ),
    ];

    let specs = canonical_components();
    for &(cat, cat_name, files) in mapping {
        let source = read_joined(files);
        let body = if cat == GalleryCategory::DataMedia {
            format!(
                "{}\n{}",
                strip_style_blocks(&render_category(cat, false)),
                strip_style_blocks(&render_category(cat, true))
            )
        } else {
            strip_style_blocks(&render_category(cat, false))
        };
        let cat_specs: Vec<_> = specs.iter().filter(|s| s.category == cat_name).collect();
        assert!(
            !cat_specs.is_empty(),
            "category {cat_name} has no manifest entries"
        );

        for spec in cat_specs {
            let instantiated = if spec.id == "ItSmartContextMenuGuard" {
                source.contains("ItAppShell {")
                    && body.contains("data-it-context-menu-guard=\"true\"")
            } else {
                source.contains(&format!("{} {{", spec.id))
            };
            assert!(
                instantiated,
                "component {} ({cat_name}) not instantiated in {:?}",
                spec.id, files
            );

            let primary_cls = spec
                .css_classes
                .first()
                .map(|c| c.strip_prefix('.').unwrap_or(c))
                .unwrap_or("");
            if !primary_cls.is_empty() && spec.id != "ItSmartContextMenuGuard" {
                assert!(
                    body.contains(primary_cls),
                    "component {} ({cat_name}) missing primary class '.{primary_cls}' in SSR HTML",
                    spec.id
                );
            }
        }
    }
}

#[test]
fn non_gallery_components_appear_in_dedicated_studio_views() {
    let checks = [
        ("ItThemeProvider", "crates/idle-theme-studio/src/app.rs"),
        (
            "ItDensityZone",
            "crates/idle-theme-studio/src/views/density_lab_panes.rs",
        ),
        ("ItIcon", "crates/idle-theme-studio/src/views/icons.rs"),
        (
            "ItAppearanceSettingsPanel",
            "crates/idle-theme-studio/src/views/settings_preview.rs",
        ),
    ];
    let root = workspace_root();
    for (id, rel) in checks {
        let src = fs::read_to_string(root.join(rel))
            .unwrap_or_else(|err| panic!("failed to read {rel}: {err}"));
        assert!(
            src.contains(&format!("{id} {{")),
            "non-gallery component {id} missing from {rel}"
        );
    }
}

#[test]
fn gallery_contains_no_stale_v1_or_v2_duplicate_labels() {
    let body = strip_style_blocks(&render_category(GalleryCategory::All, false));
    for stale in [
        "Rich InfoTip v2",
        "ItChartFrame v2",
        "ItLogConsole v2",
        "ItKpiTile v2",
        "ItCard v2",
        " v2",
        " v1",
    ] {
        assert!(
            !body.contains(stale),
            "stale version label '{stale}' found in rendered Gallery HTML"
        );
    }
}

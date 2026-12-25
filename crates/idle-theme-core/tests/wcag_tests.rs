//! Programmatic WCAG 2.1 contrast compliance tests across 16 themes x 11 swatches.

use idle_theme_core::{
    BUILTIN_SWATCHES, BUILTIN_THEMES, HexColor, Rgb8, WcagGrade, accent_ink_for_color,
    contrast_ratio, evaluate_accent_meter, evaluate_theme_wcag, find_builtin_theme,
    relative_luminance, round2,
};

#[test]
fn wcag_luminance_threshold_and_idle_midnight_exact_ratios() {
    assert_eq!(relative_luminance(Rgb8::new(0, 0, 0)), 0.0);
    assert!((relative_luminance(Rgb8::new(255, 255, 255)) - 1.0).abs() < 1e-12);
    assert!((contrast_ratio(Rgb8::new(0, 0, 0), Rgb8::new(255, 255, 255)) - 21.0).abs() < 1e-9);

    // Channel 10 -> 10/255 = 0.039215... <= 0.04045 (linear branch)
    // Channel 11 -> 11/255 = 0.043137... >  0.04045 (gamma branch)
    let below = relative_luminance(Rgb8::new(10, 10, 10));
    let expected_below = (10.0_f64 / 255.0) / 12.92;
    assert!((below - expected_below).abs() < 1e-12);

    let above = relative_luminance(Rgb8::new(11, 11, 11));
    let expected_above = (((11.0_f64 / 255.0) + 0.055) / 1.055).powf(2.4);
    assert!((above - expected_above).abs() < 1e-12);

    let midnight = find_builtin_theme("idle-midnight").expect("idle-midnight exists");
    let report = evaluate_theme_wcag(midnight);
    assert_eq!(report.text_primary_on_surface.rounded_ratio(), 14.81);
    assert_eq!(report.text_primary_on_surface.grade, WcagGrade::Aaa);
    assert_eq!(report.text_muted_on_surface.rounded_ratio(), 6.01);
    assert_eq!(report.text_muted_on_surface.grade, WcagGrade::Aa);
}

#[test]
fn all_16_themes_pass_wcag_aa_and_primary_aaa() {
    let mut global_min = f64::INFINITY;
    let mut global_max = 0.0_f64;

    for theme in &BUILTIN_THEMES {
        let report = evaluate_theme_wcag(theme);
        assert!(
            report.text_primary_passes_aaa(),
            "theme '{}' text_primary failed AAA: {:?}",
            theme.id,
            [
                &report.text_primary_on_canvas,
                &report.text_primary_on_surface,
                &report.text_primary_on_elevated
            ]
        );
        assert!(
            report.all_pass_aa(),
            "theme '{}' had failing AA pairs: {:?}",
            theme.id,
            report.failing_aa_pairs()
        );
        assert!(
            report.text_muted_on_canvas.ratio >= 4.5
                && report.text_muted_on_surface.ratio >= 4.5
                && report.text_muted_on_elevated.ratio >= 4.5
        );
        global_min = global_min.min(report.min_ratio());
        global_max = global_max.max(report.max_ratio());
    }

    assert!(global_min >= 4.5, "unexpected global min {global_min}");
    assert!(global_max <= 21.0, "unexpected global max {global_max}");
    println!(
        "16-theme WcagReport summary: min={:.2}:1 max={:.2}:1",
        round2(global_min),
        round2(global_max)
    );
}

#[test]
fn all_11_swatches_pass_aaa_on_defaults_and_aa_on_all_16_themes() {
    let midnight = find_builtin_theme("idle-midnight").expect("idle-midnight");
    let daylight = find_builtin_theme("idle-daylight").expect("idle-daylight");

    let mut min_ratio = f64::INFINITY;
    let mut max_ratio = 0.0_f64;
    let mut min_label = String::new();
    let mut max_label = String::new();

    for swatch in &BUILTIN_SWATCHES {
        let dark_meter = evaluate_accent_meter(
            swatch.dark_hex.as_rgb(),
            midnight.palette.bg_surface.as_rgb(),
        );
        assert!(
            dark_meter.passes_aaa(),
            "swatch '{}' dark failed AAA on idle-midnight: {:?}",
            swatch.id,
            dark_meter
        );
        assert_eq!(dark_meter.recommended_ink, HexColor::DARK_INK);

        let light_meter = evaluate_accent_meter(
            swatch.light_hex.as_rgb(),
            daylight.palette.bg_surface.as_rgb(),
        );
        assert!(
            light_meter.passes_aaa(),
            "swatch '{}' light failed AAA on idle-daylight: {:?}",
            swatch.id,
            light_meter
        );
        assert_eq!(light_meter.recommended_ink, HexColor::WHITE);

        for theme in &BUILTIN_THEMES {
            let fg = swatch.color_for_kind(theme.kind).as_rgb();
            let meter = evaluate_accent_meter(fg, theme.palette.bg_surface.as_rgb());
            assert!(
                meter.passes_aa(),
                "swatch '{}' failed AA on '{}': {:?}",
                swatch.id,
                theme.id,
                meter
            );
            if meter.on_surface.ratio < min_ratio {
                min_ratio = meter.on_surface.ratio;
                min_label = format!("{} on {}", swatch.id, theme.id);
            }
            if meter.on_surface.ratio > max_ratio {
                max_ratio = meter.on_surface.ratio;
                max_label = format!("{} on {}", swatch.id, theme.id);
            }
        }
    }

    assert!(min_ratio >= 4.5);
    println!(
        "16x11 swatch matrix summary: min={:.2}:1 ({}) max={:.2}:1 ({})",
        round2(min_ratio),
        min_label,
        round2(max_ratio),
        max_label
    );
}

#[test]
fn low_contrast_custom_accent_is_flagged_and_auto_ink_chooses_best() {
    let meter = evaluate_accent_meter(
        HexColor::from_hex_u32(0x1f2937).as_rgb(),
        HexColor::from_hex_u32(0x141a24).as_rgb(),
    );
    assert!(!meter.on_surface.grade.passes_aa());
    assert_eq!(meter.recommended_ink, HexColor::WHITE);
    assert!(meter.ink_on_accent.grade.passes_aaa());
    assert_eq!(
        accent_ink_for_color(HexColor::from_hex_u32(0x2dd4bf).as_rgb()),
        HexColor::DARK_INK
    );
}

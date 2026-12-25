pub fn chart_views() {
    let _good_chart = rsx! {
        div { class: "it-chart-canvas",
            svg {
                "data-it-chart": "true",
                view_box: "0 0 100 40",
            }
        }
    };
    let _bad_svg = rsx! {
        svg { view_box: "0 0 24 24" }
    };
    let _bad_btn = rsx! {
        button { class: "custom-btn", "Trade" }
    };
    let _fake_it_btn = rsx! {
        button { class: "it-fake-btn", "Fake" }
    };
    let _bad_icon_btn = rsx! {
        button { class: "it-icon-btn", "X" }
    };
    let _good_icon_btn = rsx! {
        button { class: "it-icon-btn", aria_label: "Close", "Close" }
    };
}

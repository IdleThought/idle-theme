//! Safe clipboard copy helper with graceful fallback when running headlessly.

/// Result of attempting to copy text to the system clipboard.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ClipboardResult {
    /// Text was dispatched to the active WebView clipboard API.
    Copied,
    /// Clipboard runtime is unavailable (e.g., SSR/unit tests); show read-only fallback.
    FallbackInline,
}

/// Copies `text` to the clipboard using JSON-escaped `dioxus::document::eval` on desktop.
#[must_use]
pub fn copy_text_to_clipboard(text: &str) -> ClipboardResult {
    #[cfg(feature = "desktop")]
    {
        let has_scope = dioxus::core::Runtime::try_current()
            .and_then(|rt| rt.try_current_scope_id())
            .is_some();
        if !has_scope {
            return ClipboardResult::FallbackInline;
        }
        let has_doc =
            dioxus::core::try_consume_context::<std::rc::Rc<dyn dioxus::document::Document>>()
                .is_some();
        if !has_doc {
            return ClipboardResult::FallbackInline;
        }
        let Ok(escaped) = serde_json::to_string(text) else {
            return ClipboardResult::FallbackInline;
        };
        let script = format!("navigator.clipboard?.writeText({escaped});");
        let _ = dioxus::document::eval(&script);
        ClipboardResult::Copied
    }
    #[cfg(not(feature = "desktop"))]
    {
        let _ = text;
        ClipboardResult::FallbackInline
    }
}

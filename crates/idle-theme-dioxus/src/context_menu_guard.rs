//! Headless-safe smart `contextmenu` guard preserving native WebView2 spellcheck menus on editors.

use dioxus::prelude::*;

/// Idempotent inline script suppressing native context menus on non-editable app chrome only.
///
/// Native menus stay enabled inside `textarea`, `input`, `[contenteditable="true"]`,
/// `[contenteditable=""]`, active non-empty text selections, and `[data-it-context-menu]`
/// surfaces. Desktop WebView2 hosts must also configure `with_disable_context_menu(false)`.
pub const SMART_CONTEXT_MENU_GUARD_JS: &str = r#"(function(){if(typeof document==="undefined"||typeof window==="undefined")return;if(window.__itSmartContextMenuGuard)return;window.__itSmartContextMenuGuard=true;document.addEventListener("contextmenu",function(e){if(e.defaultPrevented)return;var t=e.target;var el=t?t.nodeType===1?t:t.parentElement:null;if(el){if(el.isContentEditable)return;if(typeof el.closest==="function"){if(el.closest('textarea,input,[contenteditable="true"],[contenteditable=""],[data-it-context-menu]'))return;}}var sel=typeof window.getSelection==="function"?window.getSelection():null;if(sel){if(String(sel).trim().length!==0)return;}e.preventDefault();},false);})();"#;

/// Renders a single idempotent document-level `contextmenu` listener mounted by [`ItAppShell`].
///
/// Uses a static inline script literal (zero `<`, `>`, or `&` characters) so Dioxus embeds the
/// script directly in the template for reliable execution in WebView2 without `unsafe` or `eval`.
#[component]
pub fn ItSmartContextMenuGuard() -> Element {
    rsx! {
        script {
            id: "it-smart-context-menu-guard",
            "data-it-context-menu-guard": "true",
            r#"(function(){{if(typeof document==="undefined"||typeof window==="undefined")return;if(window.__itSmartContextMenuGuard)return;window.__itSmartContextMenuGuard=true;document.addEventListener("contextmenu",function(e){{if(e.defaultPrevented)return;var t=e.target;var el=t?t.nodeType===1?t:t.parentElement:null;if(el){{if(el.isContentEditable)return;if(typeof el.closest==="function"){{if(el.closest('textarea,input,[contenteditable="true"],[contenteditable=""],[data-it-context-menu]'))return;}}}}var sel=typeof window.getSelection==="function"?window.getSelection():null;if(sel){{if(String(sel).trim().length!==0)return;}}e.preventDefault();}},false);}})();"#
        }
    }
}

//! Deterministic generator for `ts/context_menu.ts` (part 1: types, portal, and dismissal).

use crate::export_ts::TS_HEADER;
use crate::export_ts_context_menu_dom::CONTEXT_MENU_TS_API;

/// Renders the zero-dependency, Trusted-Types-safe `context_menu.ts` helper module.
pub(crate) fn render_context_menu_ts() -> String {
    let mut out = String::from(TS_HEADER);
    out.push_str(CONTEXT_MENU_TS_CORE);
    out.push('\n');
    out.push_str(CONTEXT_MENU_TS_API);
    out
}

const CONTEXT_MENU_TS_CORE: &str = r#"import { createItIcon, type IconId } from "./icons";
import { createItSlider, type ItSliderHandle } from "./primitives";
import {
  applyItOverlayBoundsVars,
  collectItOverlayAvoidRects,
  computeItPointOverlayPosition,
  dismissItTooltip,
  ensureItOverlayLayer,
  resolveItOverlayBoundsElement,
  resolveItOverlayBoundsRect,
  type ItOverlayBoundsSource,
} from "./tooltip";

export type ItContextMenuTone = "neutral" | "accent" | "safe" | "warn" | "danger";

export interface ItContextMenuHeaderEntry {
  kind: "header";
  title: string;
  subtitle?: string;
  uppercase?: boolean;
}

export interface ItContextMenuActionEntry {
  kind: "action";
  label: string;
  icon?: IconId;
  tone?: ItContextMenuTone;
  disabled?: boolean;
  onSelect: () => void;
}

export interface ItContextMenuToggleEntry {
  kind: "toggle";
  label: string;
  icon?: IconId;
  checked: boolean;
  disabled?: boolean;
  onToggle: (nextChecked: boolean) => void;
}

export interface ItContextMenuSliderEntry {
  kind: "slider";
  label: string;
  min: number;
  max: number;
  step?: number;
  value: number;
  detents?: readonly number[];
  snapEpsilonPct?: number;
  formatValue?: (value: number) => string;
  disabled?: boolean;
  onInput?: (value: number, evt: Event) => void;
  onChange?: (value: number, evt: Event) => void;
}

export interface ItContextMenuDividerEntry {
  kind: "divider";
}

export type ItContextMenuEntry =
  | ItContextMenuHeaderEntry
  | ItContextMenuActionEntry
  | ItContextMenuToggleEntry
  | ItContextMenuSliderEntry
  | ItContextMenuDividerEntry;

export interface ItContextMenuOptions {
  ariaLabel?: string;
  className?: string;
  bounds?: ItOverlayBoundsSource;
  avoid?: readonly ItOverlayBoundsSource[];
  anchor?: Element | null;
  onClose?: () => void;
}

export interface ItContextMenuHandle {
  element: HTMLDivElement;
  close: () => void;
}

interface ActiveContextMenu {
  menu: HTMLDivElement;
  restoreFocus: HTMLElement | null;
  enabledItems: HTMLButtonElement[];
  sliderHandles: ItSliderHandle[];
  resizeObserver: ResizeObserver | null;
  rafId: number;
  onClose?: () => void;
}

let activeMenu: ActiveContextMenu | null = null;
let globalBound = false;
const attachedMenuDisposers = new WeakMap<HTMLElement, () => void>();

function appendClasses(el: Element, extra?: string): void {
  if (!extra) return;
  for (const part of extra.split(/\s+/)) {
    if (part) el.classList.add(part);
  }
}

function enabledMenuItems(menu: HTMLDivElement): HTMLButtonElement[] {
  if (activeMenu && activeMenu.menu === menu) {
    return activeMenu.enabledItems.filter((item) => !item.disabled && item.isConnected);
  }
  return Array.from(
    menu.querySelectorAll<HTMLButtonElement>(".it-menu-item:not(:disabled)"),
  );
}

function moveMenuFocus(menu: HTMLDivElement, delta: 1 | -1 | "first" | "last"): void {
  const items = enabledMenuItems(menu);
  if (items.length === 0) return;
  if (delta === "first") {
    items[0].focus();
    return;
  }
  if (delta === "last") {
    items[items.length - 1].focus();
    return;
  }
  const active = document.activeElement;
  const idx = active instanceof HTMLButtonElement ? items.indexOf(active) : -1;
  const nextIdx =
    idx === -1
      ? delta === 1
        ? 0
        : items.length - 1
      : (idx + delta + items.length) % items.length;
  items[nextIdx].focus();
}

function handleGlobalPointerDown(evt: PointerEvent): void {
  if (!activeMenu) return;
  const target = evt.target;
  if (target instanceof Node && activeMenu.menu.contains(target)) {
    return;
  }
  dismissItContextMenu();
}

function handleGlobalKeyDown(evt: KeyboardEvent): void {
  if (!activeMenu) return;
  const { menu } = activeMenu;
  if (evt.key === "Escape" || evt.key === "Tab") {
    evt.preventDefault();
    evt.stopPropagation();
    dismissItContextMenu();
    return;
  }
  const focused = document.activeElement;
  if (focused instanceof HTMLInputElement && menu.contains(focused)) {
    return;
  }
  if (evt.key === "ArrowDown") {
    evt.preventDefault();
    evt.stopPropagation();
    moveMenuFocus(menu, 1);
  } else if (evt.key === "ArrowUp") {
    evt.preventDefault();
    evt.stopPropagation();
    moveMenuFocus(menu, -1);
  } else if (evt.key === "Home") {
    evt.preventDefault();
    evt.stopPropagation();
    moveMenuFocus(menu, "first");
  } else if (evt.key === "End") {
    evt.preventDefault();
    evt.stopPropagation();
    moveMenuFocus(menu, "last");
  } else if (evt.key.length === 1 && !evt.ctrlKey && !evt.altKey && !evt.metaKey) {
    const ch = evt.key.toLowerCase();
    const items = enabledMenuItems(menu);
    const activeIdx = focused instanceof HTMLButtonElement ? items.indexOf(focused) : -1;
    for (let i = 1; i <= items.length; i += 1) {
      const cand = items[(activeIdx + i) % items.length];
      if ((cand.textContent ?? "").trim().toLowerCase().startsWith(ch)) {
        evt.preventDefault();
        cand.focus();
        break;
      }
    }
  }
}

function handleGlobalScroll(evt: Event): void {
  if (!activeMenu) return;
  const target = evt.target;
  if (target instanceof Node && activeMenu.menu.contains(target)) {
    return;
  }
  if (target === document || target === window) {
    dismissItContextMenu();
  }
}

function handleWindowBlur(): void {
  dismissItContextMenu();
}

let lastViewportW = typeof window !== "undefined" ? window.innerWidth : 0;
function handleWindowResize(): void {
  if (typeof window !== "undefined" && window.innerWidth === lastViewportW) return;
  lastViewportW = typeof window !== "undefined" ? window.innerWidth : 0;
  dismissItContextMenu();
}

function bindGlobal(): void {
  if (globalBound) return;
  document.addEventListener("pointerdown", handleGlobalPointerDown, true);
  document.addEventListener("keydown", handleGlobalKeyDown, true);
  window.addEventListener("scroll", handleGlobalScroll, { capture: true, passive: true });
  window.addEventListener("blur", handleWindowBlur);
  window.addEventListener("resize", handleWindowResize, { passive: true });
  globalBound = true;
}

function unbindGlobal(): void {
  if (!globalBound) return;
  document.removeEventListener("pointerdown", handleGlobalPointerDown, true);
  document.removeEventListener("keydown", handleGlobalKeyDown, true);
  window.removeEventListener("scroll", handleGlobalScroll, true);
  window.removeEventListener("blur", handleWindowBlur);
  window.removeEventListener("resize", handleWindowResize);
  globalBound = false;
}

export function dismissItContextMenu(): void {
  if (!activeMenu) {
    unbindGlobal();
    return;
  }
  const current = activeMenu;
  activeMenu = null;
  unbindGlobal();
  if (current.rafId !== 0 && typeof cancelAnimationFrame === "function") {
    cancelAnimationFrame(current.rafId);
  }
  current.resizeObserver?.disconnect();
  for (const slider of current.sliderHandles) {
    slider.destroy();
  }
  current.menu.remove();
  if (current.restoreFocus && current.restoreFocus.isConnected) {
    current.restoreFocus.focus();
  }
  current.onClose?.();
}
"#;

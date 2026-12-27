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
import { dismissItTooltip } from "./tooltip";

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
  onClose?: () => void;
}

export interface ItContextMenuHandle {
  element: HTMLDivElement;
  close: () => void;
}

interface ActiveContextMenu {
  menu: HTMLDivElement;
  sliderHandles: ItSliderHandle[];
  onClose?: () => void;
}

const MENU_MARGIN = 8;

let layerEl: HTMLDivElement | null = null;
let activeMenu: ActiveContextMenu | null = null;
let globalBound = false;

function ensureLayer(): HTMLDivElement {
  if (layerEl && layerEl.isConnected) {
    return layerEl;
  }
  const existing = document.querySelector(".it-tooltip-layer");
  if (existing instanceof HTMLDivElement) {
    layerEl = existing;
    return existing;
  }
  const created = document.createElement("div");
  created.className = "it-tooltip-layer";
  document.body.appendChild(created);
  layerEl = created;
  return created;
}

function roundPct(value: number): number {
  if (!Number.isFinite(value)) return 0;
  return Math.round(Math.min(100, Math.max(0, value)) * 1000) / 1000;
}

function appendClasses(el: Element, extra?: string): void {
  if (!extra) return;
  for (const part of extra.split(/\s+/)) {
    if (part) el.classList.add(part);
  }
}

function positionMenuPct(
  clientX: number,
  clientY: number,
  menu: HTMLDivElement,
  layer: HTMLDivElement,
): void {
  const lr = layer.getBoundingClientRect();
  const mr = menu.getBoundingClientRect();
  const vw = lr.width;
  const vh = lr.height;
  if (!Number.isFinite(vw) || !Number.isFinite(vh) || vw <= 1 || vh <= 1) return;

  const ax = clientX - lr.left;
  const ay = clientY - lr.top;
  const mw = Number.isFinite(mr.width) ? Math.max(0, mr.width) : 0;
  const mh = Number.isFinite(mr.height) ? Math.max(0, mr.height) : 0;

  const rawX = ax + mw > vw - MENU_MARGIN && ax - mw >= MENU_MARGIN ? ax - mw : ax;
  const rawY = ay + mh > vh - MENU_MARGIN && ay - mh >= MENU_MARGIN ? ay - mh : ay;

  const maxX = Math.max(MENU_MARGIN, vw - mw - MENU_MARGIN);
  const maxY = Math.max(MENU_MARGIN, vh - mh - MENU_MARGIN);
  const x = Math.min(maxX, Math.max(MENU_MARGIN, rawX));
  const y = Math.min(maxY, Math.max(MENU_MARGIN, rawY));

  menu.style.left = `${roundPct((x / vw) * 100)}%`;
  menu.style.top = `${roundPct((y / vh) * 100)}%`;
}

function enabledMenuItems(menu: HTMLDivElement): HTMLButtonElement[] {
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
  if (evt.key === "Escape") {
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
  }
}

function handleGlobalScroll(evt: Event): void {
  if (!activeMenu) return;
  const target = evt.target;
  if (target instanceof Node && activeMenu.menu.contains(target)) {
    return;
  }
  dismissItContextMenu();
}

function handleWindowBlur(): void {
  dismissItContextMenu();
}

function handleWindowResize(): void {
  dismissItContextMenu();
}

function bindGlobal(): void {
  if (globalBound) return;
  document.addEventListener("pointerdown", handleGlobalPointerDown, true);
  document.addEventListener("keydown", handleGlobalKeyDown, true);
  window.addEventListener("scroll", handleGlobalScroll, true);
  window.addEventListener("blur", handleWindowBlur);
  window.addEventListener("resize", handleWindowResize);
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
  for (const slider of current.sliderHandles) {
    slider.destroy();
  }
  current.menu.remove();
  current.onClose?.();
}
"#;

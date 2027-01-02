//! Deterministic generator for `ts/primitives.ts` (part 1: types and interactive controls).

use crate::export_ts::TS_HEADER;
use crate::export_ts_primitives_ext::PRIMITIVES_TS_LAYOUT;
use crate::export_ts_primitives_hotkey::PRIMITIVES_TS_HOTKEY;
use crate::export_ts_primitives_overlay::PRIMITIVES_TS_OVERLAY;
use crate::export_ts_primitives_signal::PRIMITIVES_TS_SIGNAL;
use crate::export_ts_primitives_slider::PRIMITIVES_TS_SLIDER;

/// Renders the zero-dependency, Trusted-Types-safe `primitives.ts` factory module.
pub(crate) fn render_primitives_ts() -> String {
    let mut out = String::from(TS_HEADER);
    out.push_str(PRIMITIVES_TS_CONTROLS);
    out.push('\n');
    out.push_str(PRIMITIVES_TS_LAYOUT);
    out.push('\n');
    out.push_str(PRIMITIVES_TS_SIGNAL);
    out.push('\n');
    out.push_str(PRIMITIVES_TS_SLIDER);
    out.push('\n');
    out.push_str(PRIMITIVES_TS_OVERLAY);
    out.push('\n');
    out.push_str(PRIMITIVES_TS_HOTKEY);
    out
}

const PRIMITIVES_TS_CONTROLS: &str = r#"import { createItIcon, type IconId, type IconSize } from "./icons";
import { themeToggleIcon, themeToggleLabel, toggledThemeKind } from "./theme_apply";
import type { ThemeKind } from "./theme_types";
import {
  applyItOverlayBoundsVars,
  attachItTooltip,
  collectItOverlayAvoidRects,
  computeItAnchoredOverlayPosition,
  dismissItTooltip,
  disposeItTooltip,
  ensureItOverlayLayer,
  refreshItTooltip,
  resolveItOverlayBoundsElement,
  resolveItOverlayBoundsRect,
  type ItOverlayBoundsSource,
  type ItTooltipPlacement,
} from "./tooltip";

export type ItButtonVariant = "default" | "primary" | "danger" | "warn" | "safe" | "ghost";
export type ItIconButtonVariant = "default" | "ghost" | "danger";
export type ItControlSize = "sm" | "md" | "lg";
export type ItTone = "neutral" | "accent" | "safe" | "warn" | "danger" | "info" | "muted";
export type ItTileTone = "default" | "accent" | "safe" | "warn" | "danger" | "info";

export interface ItThemeToggleControlOptions {
  kind: ThemeKind;
  onToggle: (nextKind: ThemeKind) => void;
  size?: ItControlSize;
  variant?: "default" | "ghost";
  disabled?: boolean;
  placement?: ItTooltipPlacement;
  bounds?: ItOverlayBoundsSource;
  avoid?: readonly ItOverlayBoundsSource[];
  ariaLabel?: string;
}

export interface ItThemeToggleHandle {
  element: HTMLButtonElement;
  setKind: (kind: ThemeKind) => void;
  destroy: () => void;
}

export interface ItTooltipAttachProps {
  tooltip?: string | (() => string);
  tooltipPlacement?: ItTooltipPlacement;
  tooltipMultiline?: boolean;
  tooltipBounds?: ItOverlayBoundsSource;
  tooltipAvoid?: readonly ItOverlayBoundsSource[];
}

export interface ItButtonOptions extends ItTooltipAttachProps {
  label?: string;
  variant?: ItButtonVariant;
  size?: "default" | "sm";
  leadingIcon?: IconId;
  trailingIcon?: IconId;
  disabled?: boolean;
  loading?: boolean;
  pressed?: boolean;
  active?: boolean;
  type?: "button" | "submit" | "reset";
  ariaLabel?: string;
  className?: string;
  onClick?: (evt: MouseEvent) => void;
}

export interface ItIconButtonOptions {
  icon: IconId;
  ariaLabel: string;
  variant?: ItIconButtonVariant;
  size?: "default" | "sm";
  disabled?: boolean;
  pressed?: boolean;
  expanded?: boolean;
  active?: boolean;
  tooltip?: string | (() => string);
  showTooltip?: boolean;
  placement?: ItTooltipPlacement;
  tooltipPlacement?: ItTooltipPlacement;
  multiline?: boolean;
  tooltipMultiline?: boolean;
  bounds?: ItOverlayBoundsSource;
  tooltipBounds?: ItOverlayBoundsSource;
  avoid?: readonly ItOverlayBoundsSource[];
  tooltipAvoid?: readonly ItOverlayBoundsSource[];
  className?: string;
  onClick?: (evt: MouseEvent) => void;
}

export interface ItBadgeOptions extends ItTooltipAttachProps {
  text: string;
  tone?: ItTone;
  size?: "default" | "sm";
  pill?: boolean;
  leadingDot?: boolean;
  leadingIcon?: IconId;
  uppercase?: boolean;
  numeric?: boolean;
  wrap?: boolean;
  pulse?: boolean;
  live?: boolean;
  signalActive?: boolean;
  muted?: boolean;
  deafened?: boolean;
  className?: string;
}

export interface ItTileOptions extends ItTooltipAttachProps {
  tone?: ItTileTone;
  interactive?: boolean;
  selected?: boolean;
  header?: Node;
  body?: Node | readonly Node[];
  footer?: Node;
  className?: string;
  onClick?: (evt: MouseEvent) => void;
}

export interface ItSettingRowOptions extends ItTooltipAttachProps {
  label: string;
  description?: string;
  control: Node;
  disabled?: boolean;
  className?: string;
}

export interface ItPageHeaderOptions {
  title: string;
  subtitle?: string;
  eyebrow?: string;
  headingLevel?: 1 | 2 | 3 | 4 | 5 | 6;
  leading?: Node;
  badge?: Node;
  actions?: Node;
  compact?: boolean;
  className?: string;
}

export interface ItInlineConfirmOptions extends ItTooltipAttachProps {
  label: string;
  confirmLabel?: string;
  cancelLabel?: string;
  variant?: ItButtonVariant;
  size?: "default" | "sm";
  disabled?: boolean;
  armed?: boolean;
  className?: string;
  onConfirm?: () => void;
}

export interface ItInlineConfirmHandle {
  element: HTMLDivElement;
  setArmed: (armed: boolean) => void;
  isArmed: () => boolean;
  destroy: () => void;
}

function appendExtraClasses(el: Element, extra?: string): void {
  if (!extra) return;
  for (const part of extra.split(/\s+/)) {
    if (part) el.classList.add(part);
  }
}

function attachOptionalItTooltip(el: HTMLElement, options?: ItTooltipAttachProps): (() => void) | null {
  if (!options?.tooltip) return null;
  return attachItTooltip(el, options.tooltip, {
    placement: options.tooltipPlacement ?? "auto",
    multiline: options.tooltipMultiline ?? false,
    bounds: options.tooltipBounds,
    avoid: options.tooltipAvoid,
  });
}

function toggleIconSize(size: ItControlSize): IconSize {
  if (size === "sm") return "xs";
  if (size === "lg") return "md";
  return "sm";
}

function badgeDotClass(tone: ItTone): string {
  if (tone === "safe" || tone === "warn" || tone === "danger") return `is-${tone}`;
  if (tone === "accent" || tone === "info") return "is-info";
  return "is-muted";
}

export function createItThemeToggle(options: ItThemeToggleControlOptions): ItThemeToggleHandle {
  const btn = document.createElement("button");
  btn.type = "button";
  btn.className = "it-icon-btn";
  btn.setAttribute("aria-label", options.ariaLabel ?? themeToggleLabel(options.kind));
  const size: ItControlSize = options.size ?? "md";
  const iconSize = toggleIconSize(size);
  let currentKind: ThemeKind = options.kind;
  let customLabel = options.ariaLabel;

  if (size === "sm") btn.classList.add("is-sm");
  if (options.variant === "ghost") btn.classList.add("is-ghost");
  if (options.disabled) {
    btn.disabled = true;
    btn.setAttribute("aria-disabled", "true");
  }

  let appliedLabel = "";
  const sync = (nextKind: ThemeKind, refresh = true): void => {
    const kindChanged = nextKind !== currentKind || btn.dataset.itThemeToggle !== nextKind;
    currentKind = nextKind;
    const labelText = customLabel ?? themeToggleLabel(currentKind);
    if (btn.dataset.itThemeToggle !== currentKind) btn.dataset.itThemeToggle = currentKind;
    if (appliedLabel !== labelText) {
      appliedLabel = labelText;
      btn.setAttribute("aria-label", labelText);
    }
    if (kindChanged || !btn.firstChild) {
      btn.replaceChildren(createItIcon(themeToggleIcon(currentKind), iconSize));
    }
    if (refresh && kindChanged) refreshItTooltip(btn);
  };

  sync(currentKind, false);
  const disposeTooltip = attachItTooltip(
    btn,
    () => customLabel ?? themeToggleLabel(currentKind),
    {
      placement: options.placement ?? "bottom",
      bounds: options.bounds,
      avoid: options.avoid,
    },
  );

  const onClick = (): void => {
    if (btn.disabled) return;
    options.onToggle(toggledThemeKind(currentKind));
  };
  btn.addEventListener("click", onClick);

  return {
    element: btn,
    setKind: (nextKind: ThemeKind): void => {
      customLabel = options.ariaLabel;
      sync(nextKind);
    },
    destroy: (): void => {
      btn.removeEventListener("click", onClick);
      disposeTooltip();
    },
  };
}

export function createItButton(options: ItButtonOptions): HTMLButtonElement {
  const btn = document.createElement("button");
  btn.type = options.type ?? "button";
  btn.className = "it-btn";
  if (options.variant && options.variant !== "default") {
    btn.classList.add(`is-${options.variant}`);
  }
  const size = options.size ?? "default";
  if (size === "sm") btn.classList.add("is-sm");
  if (options.active) btn.classList.add("is-active");
  if (options.loading) { btn.classList.add("is-loading"); btn.setAttribute("aria-busy", "true"); btn.setAttribute("aria-disabled", "true"); }
  if (options.disabled) { btn.disabled = true; btn.setAttribute("aria-disabled", "true"); }
  if (options.pressed !== undefined) btn.setAttribute("aria-pressed", options.pressed ? "true" : "false");
  if (options.ariaLabel) btn.setAttribute("aria-label", options.ariaLabel);
  appendExtraClasses(btn, options.className);
  const iconSize: IconSize = size === "sm" ? "xs" : "sm";
  if (options.loading) { const sp = document.createElement("span"); sp.className = "it-spinner is-sm"; sp.setAttribute("aria-hidden", "true"); btn.appendChild(sp); }
  else if (options.leadingIcon) btn.appendChild(createItIcon(options.leadingIcon, iconSize));
  if (options.label) { const labelEl = document.createElement("span"); labelEl.textContent = options.label; btn.appendChild(labelEl); }
  if (options.trailingIcon) btn.appendChild(createItIcon(options.trailingIcon, iconSize));
  if (options.onClick) { btn.addEventListener("click", (evt) => { if (!btn.disabled && btn.getAttribute("aria-busy") !== "true") options.onClick?.(evt); }); }
  attachOptionalItTooltip(btn, options);
  return btn;
}

export function createItIconButton(options: ItIconButtonOptions): HTMLButtonElement {
  const btn = document.createElement("button");
  btn.type = "button";
  btn.className = "it-icon-btn";
  btn.setAttribute("aria-label", options.ariaLabel);
  const size = options.size ?? "default";
  if (size === "sm") btn.classList.add("is-sm");
  if (options.variant && options.variant !== "default") btn.classList.add(`is-${options.variant}`);
  if (options.active) btn.classList.add("is-active");
  if (options.pressed !== undefined) btn.setAttribute("aria-pressed", options.pressed ? "true" : "false");
  if (options.expanded !== undefined) btn.setAttribute("aria-expanded", options.expanded ? "true" : "false");
  if (options.disabled) { btn.disabled = true; btn.setAttribute("aria-disabled", "true"); }
  appendExtraClasses(btn, options.className);
  btn.appendChild(createItIcon(options.icon, size === "sm" ? "xs" : "sm"));

  if (options.showTooltip !== false) {
    attachItTooltip(btn, options.tooltip ?? options.ariaLabel, {
      placement: options.tooltipPlacement ?? options.placement ?? "auto",
      multiline: options.tooltipMultiline ?? options.multiline ?? false,
      bounds: options.tooltipBounds ?? options.bounds,
      avoid: options.tooltipAvoid ?? options.avoid,
    });
  }
  if (options.onClick) {
    btn.addEventListener("click", (evt) => {
      if (!btn.disabled) options.onClick?.(evt);
    });
  }
  return btn;
}

export function createItBadge(options: ItBadgeOptions): HTMLSpanElement {
  const badge = document.createElement("span");
  const tone: ItTone = options.tone ?? "neutral";
  badge.className = `it-badge is-${tone}`;
  if (options.uppercase) badge.classList.add("is-uppercase");
  if (options.numeric) badge.classList.add("it-num");
  if (options.pill) badge.classList.add("is-pill");
  if (options.size === "sm") badge.classList.add("is-sm");
  if (options.wrap) badge.classList.add("is-wrap");
  if (options.pulse) badge.classList.add("is-pulse");
  if (options.signalActive) badge.classList.add("is-signal-active");
  if (options.muted) badge.classList.add("is-muted");
  if (options.deafened) badge.classList.add("is-deafened");
  if (options.live) {
    badge.setAttribute("role", "status");
    badge.setAttribute("aria-live", "polite");
  }
  appendExtraClasses(badge, options.className);

  if (options.leadingDot) {
    const dot = document.createElement("span");
    dot.className = `it-dot ${badgeDotClass(tone)}`;
    if (options.pulse) dot.classList.add("is-pulse");
    dot.setAttribute("aria-hidden", "true");
    badge.appendChild(dot);
  } else if (options.leadingIcon) {
    badge.appendChild(createItIcon(options.leadingIcon, "xs"));
  } else if (options.signalActive) {
    const bars = document.createElement("span");
    bars.className = "it-signal-bars";
    bars.setAttribute("aria-hidden", "true");
    bars.appendChild(document.createElement("span"));
    bars.appendChild(document.createElement("span"));
    bars.appendChild(document.createElement("span"));
    badge.appendChild(bars);
    const sr = document.createElement("span"); sr.className = "it-sr-only"; sr.textContent = "Speaking"; badge.appendChild(sr);
  }
  const textEl = document.createElement("span");
  textEl.className = "it-badge-text";
  textEl.textContent = options.text;
  badge.appendChild(textEl);
  attachOptionalItTooltip(badge, options);
  return badge;
}

export function setItBadgeText(badge: HTMLElement, text: string): void {
  const textEl = badge.querySelector(".it-badge-text");
  if (textEl) {
    if (textEl.textContent !== text) textEl.textContent = text;
  } else if (badge.textContent !== text) {
    badge.textContent = text;
  }
}
"#;

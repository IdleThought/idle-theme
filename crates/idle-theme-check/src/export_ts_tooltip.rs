//! Deterministic generator for `ts/tooltip.ts` (Trusted-Types-safe single-active tooltip portal).

use crate::export_ts::TS_HEADER;
use crate::export_ts_overlay_geom::OVERLAY_GEOM_TS;

/// Renders the zero-dependency, Trusted-Types-safe `tooltip.ts` portal coordinator.
pub(crate) fn render_tooltip_ts() -> String {
    let mut out = String::from(TS_HEADER);
    out.push_str(OVERLAY_GEOM_TS);
    out.push('\n');
    out.push_str(TOOLTIP_TS_BODY);
    out
}

const TOOLTIP_TS_BODY: &str = r#"export type ItTooltipPlacement = "auto" | "top" | "bottom" | "left" | "right";

export interface ItTooltipOptions {
  placement?: ItTooltipPlacement;
  multiline?: boolean;
  bounds?: ItOverlayBoundsSource;
  avoid?: readonly ItOverlayBoundsSource[];
}

interface ActiveTooltipState {
  owner: symbol;
  target: HTMLElement;
  bubble: HTMLSpanElement;
  getText: () => string;
  placement: ItTooltipPlacement;
  multiline: boolean;
  bounds?: ItOverlayBoundsSource;
  avoid?: readonly ItOverlayBoundsSource[];
}

let activeState: ActiveTooltipState | null = null;
let listenersBound = false;

function handleGlobalKeydown(evt: KeyboardEvent): void {
  if (evt.key === "Escape") {
    dismissItTooltip();
  }
}

function handleGlobalScroll(): void {
  dismissItTooltip();
}

function handleGlobalPointerdown(): void {
  dismissItTooltip();
}

function handleGlobalResize(): void {
  dismissItTooltip();
}

function handleGlobalBlur(): void {
  dismissItTooltip();
}

function bindGlobalListeners(): void {
  if (listenersBound) return;
  document.addEventListener("keydown", handleGlobalKeydown, true);
  window.addEventListener("scroll", handleGlobalScroll, true);
  document.addEventListener("pointerdown", handleGlobalPointerdown, true);
  window.addEventListener("resize", handleGlobalResize, true);
  window.addEventListener("blur", handleGlobalBlur);
  listenersBound = true;
}

function unbindGlobalListeners(): void {
  if (!listenersBound) return;
  document.removeEventListener("keydown", handleGlobalKeydown, true);
  window.removeEventListener("scroll", handleGlobalScroll, true);
  document.removeEventListener("pointerdown", handleGlobalPointerdown, true);
  window.removeEventListener("resize", handleGlobalResize, true);
  window.removeEventListener("blur", handleGlobalBlur);
  listenersBound = false;
}

export function dismissItTooltip(): void {
  if (!activeState) {
    unbindGlobalListeners();
    return;
  }
  activeState.bubble.remove();
  activeState = null;
  unbindGlobalListeners();
}

function showTooltip(
  owner: symbol,
  target: HTMLElement,
  getText: () => string,
  placement: ItTooltipPlacement,
  multiline: boolean,
  bounds?: ItOverlayBoundsSource,
  avoid?: readonly ItOverlayBoundsSource[],
): void {
  const value = getText().trim();
  if (!value || !target.isConnected) {
    dismissItTooltip();
    return;
  }
  dismissItTooltip();

  const layer = ensureItOverlayLayer();
  const bubble = document.createElement("span");
  bubble.className = multiline ? "it-tooltip is-multiline" : "it-tooltip";
  bubble.setAttribute("role", "tooltip");
  bubble.setAttribute("data-it-ready", "false");
  if (placement === "bottom" || placement === "left" || placement === "right") {
    bubble.setAttribute("data-it-placement", placement);
  }
  bubble.textContent = value;
  bubble.style.left = "0%";
  bubble.style.top = "0%";
  layer.appendChild(bubble);

  const layerRect = layer.getBoundingClientRect();
  const boundsRect = resolveItOverlayBoundsRect(layerRect, target, bounds);
  const avoidRects = collectItOverlayAvoidRects(layerRect, target, avoid);
  applyItOverlayBoundsVars(bubble, boundsRect, layerRect);

  const pos = computeItAnchoredOverlayPosition(
    target.getBoundingClientRect(),
    bubble.getBoundingClientRect(),
    layerRect,
    boundsRect,
    avoidRects,
    placement,
    false,
  );
  if (!pos) {
    bubble.remove();
    return;
  }
  bubble.style.left = `${pos.leftPct}%`;
  bubble.style.top = `${pos.topPct}%`;
  bubble.setAttribute("data-it-ready", "true");

  activeState = { owner, target, bubble, getText, placement, multiline, bounds, avoid };
  bindGlobalListeners();
}

export function attachItTooltip(
  target: HTMLElement,
  text: string | (() => string),
  options?: ItTooltipOptions,
): () => void {
  const owner = Symbol("it-tooltip");
  const getText = typeof text === "function" ? text : (): string => text;
  const placement: ItTooltipPlacement = options?.placement ?? "auto";
  const multiline = options?.multiline ?? false;
  const bounds = options?.bounds;
  const avoid = options?.avoid;
  let pointerDown = false;
  let suppressed = false;

  const closeIfOwner = (): void => {
    if (activeState && activeState.owner === owner) {
      dismissItTooltip();
    }
  };

  const onPointerDown = (): void => {
    pointerDown = true;
    suppressed = true;
    closeIfOwner();
  };
  const onPointerUp = (): void => {
    pointerDown = false;
  };
  const onPointerCancel = (): void => {
    pointerDown = false;
  };
  const onClick = (): void => {
    suppressed = true;
    closeIfOwner();
  };
  const onMouseEnter = (): void => {
    suppressed = false;
    showTooltip(owner, target, getText, placement, multiline, bounds, avoid);
  };
  const onMouseLeave = (): void => {
    suppressed = false;
    pointerDown = false;
    closeIfOwner();
  };
  const onFocusIn = (): void => {
    if (!pointerDown && !suppressed) {
      showTooltip(owner, target, getText, placement, multiline, bounds, avoid);
    }
  };
  const onFocusOut = (): void => {
    suppressed = false;
    pointerDown = false;
    closeIfOwner();
  };
  const onKeyDown = (evt: KeyboardEvent): void => {
    if (evt.key === "Escape") {
      suppressed = true;
      closeIfOwner();
    }
  };

  target.addEventListener("pointerdown", onPointerDown);
  target.addEventListener("pointerup", onPointerUp);
  target.addEventListener("pointercancel", onPointerCancel);
  target.addEventListener("click", onClick);
  target.addEventListener("mouseenter", onMouseEnter);
  target.addEventListener("mouseleave", onMouseLeave);
  target.addEventListener("focusin", onFocusIn);
  target.addEventListener("focusout", onFocusOut);
  target.addEventListener("keydown", onKeyDown);

  return (): void => {
    target.removeEventListener("pointerdown", onPointerDown);
    target.removeEventListener("pointerup", onPointerUp);
    target.removeEventListener("pointercancel", onPointerCancel);
    target.removeEventListener("click", onClick);
    target.removeEventListener("mouseenter", onMouseEnter);
    target.removeEventListener("mouseleave", onMouseLeave);
    target.removeEventListener("focusin", onFocusIn);
    target.removeEventListener("focusout", onFocusOut);
    target.removeEventListener("keydown", onKeyDown);
    closeIfOwner();
  };
}
"#;

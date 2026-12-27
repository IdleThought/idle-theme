//! Deterministic generator for `ts/tooltip.ts` (Trusted-Types-safe single-active tooltip portal).

use crate::export_ts::TS_HEADER;

/// Renders the zero-dependency, Trusted-Types-safe `tooltip.ts` portal coordinator.
pub(crate) fn render_tooltip_ts() -> String {
    let mut out = String::from(TS_HEADER);
    out.push_str(TOOLTIP_TS_BODY);
    out
}

const TOOLTIP_TS_BODY: &str = r#"export type ItTooltipPlacement = "auto" | "top" | "bottom" | "left" | "right";

export interface ItTooltipOptions {
  placement?: ItTooltipPlacement;
  multiline?: boolean;
}

interface ActiveTooltipState {
  owner: symbol;
  target: HTMLElement;
  bubble: HTMLSpanElement;
  getText: () => string;
  placement: ItTooltipPlacement;
  multiline: boolean;
}

const GAP = 6;
const MARGIN = 8;

let layerEl: HTMLDivElement | null = null;
let activeState: ActiveTooltipState | null = null;
let listenersBound = false;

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
  const clamped = Math.min(100, Math.max(0, value));
  return Math.round(clamped * 1000) / 1000;
}

function computePositionPct(
  trigger: DOMRect,
  bubble: DOMRect,
  layer: DOMRect,
  placement: ItTooltipPlacement,
): { leftPct: number; topPct: number } | null {
  const vw = layer.width;
  const vh = layer.height;
  if (!Number.isFinite(vw) || !Number.isFinite(vh) || vw <= 1 || vh <= 1) {
    return null;
  }
  const tx = trigger.left - layer.left;
  const ty = trigger.top - layer.top;
  const tw = trigger.width;
  const th = trigger.height;
  const ow = Number.isFinite(bubble.width) ? Math.max(0, bubble.width) : 0;
  const oh = Number.isFinite(bubble.height) ? Math.max(0, bubble.height) : 0;
  const maxX = Math.max(MARGIN, vw - ow - MARGIN);
  const maxY = Math.max(MARGIN, vh - oh - MARGIN);

  let x = MARGIN;
  let y = MARGIN;
  if (placement === "left" || placement === "right") {
    const leftX = tx - ow - GAP;
    const rightX = tx + tw + GAP;
    const leftFits = leftX >= MARGIN;
    const rightFits = rightX + ow <= vw - MARGIN;
    const chosenX =
      placement === "left"
        ? leftFits || !rightFits
          ? leftX
          : rightX
        : rightFits || !leftFits
          ? rightX
          : leftX;
    x = Math.min(maxX, Math.max(MARGIN, chosenX));
    y = Math.min(maxY, Math.max(MARGIN, ty + (th - oh) * 0.5));
  } else {
    const topY = ty - oh - GAP;
    const botY = ty + th + GAP;
    const topFits = topY >= MARGIN;
    const botFits = botY + oh <= vh - MARGIN;
    let chosenY = topY;
    if (placement === "bottom") {
      chosenY = botFits || (!topFits && vh - (ty + th) >= ty) ? botY : topY;
    } else if (placement === "auto") {
      chosenY = topFits || (!botFits && ty >= vh - (ty + th)) ? topY : botY;
    }
    x = Math.min(maxX, Math.max(MARGIN, tx + (tw - ow) * 0.5));
    y = Math.min(maxY, Math.max(MARGIN, chosenY));
  }

  return {
    leftPct: roundPct((x / vw) * 100),
    topPct: roundPct((y / vh) * 100),
  };
}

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

function bindGlobalListeners(): void {
  if (listenersBound) return;
  document.addEventListener("keydown", handleGlobalKeydown, true);
  window.addEventListener("scroll", handleGlobalScroll, true);
  document.addEventListener("pointerdown", handleGlobalPointerdown, true);
  window.addEventListener("resize", handleGlobalResize, true);
  listenersBound = true;
}

function unbindGlobalListeners(): void {
  if (!listenersBound) return;
  document.removeEventListener("keydown", handleGlobalKeydown, true);
  window.removeEventListener("scroll", handleGlobalScroll, true);
  document.removeEventListener("pointerdown", handleGlobalPointerdown, true);
  window.removeEventListener("resize", handleGlobalResize, true);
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
): void {
  const value = getText().trim();
  if (!value || !target.isConnected) {
    dismissItTooltip();
    return;
  }
  dismissItTooltip();

  const layer = ensureLayer();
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

  const pos = computePositionPct(
    target.getBoundingClientRect(),
    bubble.getBoundingClientRect(),
    layer.getBoundingClientRect(),
    placement,
  );
  if (!pos) {
    bubble.remove();
    return;
  }
  bubble.style.left = `${pos.leftPct}%`;
  bubble.style.top = `${pos.topPct}%`;
  bubble.setAttribute("data-it-ready", "true");

  activeState = { owner, target, bubble, getText, placement, multiline };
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
    showTooltip(owner, target, getText, placement, multiline);
  };
  const onMouseLeave = (): void => {
    suppressed = false;
    pointerDown = false;
    closeIfOwner();
  };
  const onFocusIn = (): void => {
    if (!pointerDown && !suppressed) {
      showTooltip(owner, target, getText, placement, multiline);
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

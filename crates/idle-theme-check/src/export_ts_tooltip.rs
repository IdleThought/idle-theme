//! Deterministic generator for `ts/tooltip.ts` (centralized config, host bridge, and portal).

use crate::export_ts::TS_HEADER;
use crate::export_ts_overlay_geom::OVERLAY_GEOM_TS;

#[path = "export_ts_tooltip_runtime.rs"]
mod runtime;

/// Renders the zero-dependency, Trusted-Types-safe `tooltip.ts` portal coordinator.
pub(crate) fn render_tooltip_ts() -> String {
    let mut out = String::from(TS_HEADER);
    out.push_str(OVERLAY_GEOM_TS);
    out.push('\n');
    out.push_str(runtime::TOOLTIP_CONFIG_HOST_TS);
    out.push('\n');
    out.push_str(TOOLTIP_TS_BODY);
    out
}

const TOOLTIP_TS_BODY: &str = r#"interface ActiveTooltipState {
  owner: symbol;
  seq: number;
  target: HTMLElement;
  bubble: HTMLSpanElement | null;
  viaHost: boolean;
  getText: () => string;
  placement: ItTooltipPlacement;
  multiline: boolean;
  bounds?: ItOverlayBoundsSource;
  avoid?: readonly ItOverlayBoundsSource[];
}

let activeState: ActiveTooltipState | null = null;
let listenersBound = false;
let pendingShowTimer: ReturnType<typeof setTimeout> | null = null;
let pendingHideTimer: ReturnType<typeof setTimeout> | null = null;
let pendingAutoHideTimer: ReturnType<typeof setTimeout> | null = null;
const attachedDisposers = new WeakMap<HTMLElement, () => void>();

function clearShowTimer(): void {
  if (pendingShowTimer !== null) {
    clearTimeout(pendingShowTimer);
    pendingShowTimer = null;
  }
}

function clearHideTimer(): void {
  if (pendingHideTimer !== null) {
    clearTimeout(pendingHideTimer);
    pendingHideTimer = null;
  }
}

function clearAutoHideTimer(): void {
  if (pendingAutoHideTimer !== null) {
    clearTimeout(pendingAutoHideTimer);
    pendingAutoHideTimer = null;
  }
}

function handleGlobalKeydown(evt: KeyboardEvent): void {
  if (evt.key === "Escape") dismissItTooltip();
}

function handleGlobalScroll(): void {
  dismissItTooltip();
}

function handleGlobalPointerdown(): void {
  dismissItTooltip();
}

function handleGlobalPointermove(): void {
  if (activeState && !activeState.target.isConnected) {
    dismissItTooltip();
  }
}

function handleGlobalResize(): void {
  dismissItTooltip();
}

function handleGlobalBlur(): void {
  dismissItTooltip();
}

function handleVisibilityChange(): void {
  if (typeof document !== "undefined" && document.hidden) {
    dismissItTooltip();
  }
}

function bindGlobalListeners(): void {
  if (listenersBound) return;
  document.addEventListener("keydown", handleGlobalKeydown, true);
  window.addEventListener("scroll", handleGlobalScroll, true);
  document.addEventListener("pointerdown", handleGlobalPointerdown, true);
  document.addEventListener("pointermove", handleGlobalPointermove, true);
  window.addEventListener("resize", handleGlobalResize, true);
  window.addEventListener("blur", handleGlobalBlur);
  document.addEventListener("visibilitychange", handleVisibilityChange);
  listenersBound = true;
}

function unbindGlobalListeners(): void {
  if (!listenersBound) return;
  document.removeEventListener("keydown", handleGlobalKeydown, true);
  window.removeEventListener("scroll", handleGlobalScroll, true);
  document.removeEventListener("pointerdown", handleGlobalPointerdown, true);
  document.removeEventListener("pointermove", handleGlobalPointermove, true);
  window.removeEventListener("resize", handleGlobalResize, true);
  window.removeEventListener("blur", handleGlobalBlur);
  document.removeEventListener("visibilitychange", handleVisibilityChange);
  listenersBound = false;
}

export function dismissItTooltip(): void {
  clearShowTimer();
  clearHideTimer();
  clearAutoHideTimer();
  if (!activeState) {
    unbindGlobalListeners();
    return;
  }
  const prev = activeState;
  activeState = null;
  if (prev.bubble) {
    prev.bubble.remove();
  }
  if (prev.viaHost && hostAdapter) {
    void hostAdapter.hide(prev.seq);
  }
  unbindGlobalListeners();
}

function positionDomBubble(
  bubble: HTMLSpanElement,
  target: HTMLElement,
  placement: ItTooltipPlacement,
  bounds?: ItOverlayBoundsSource,
  avoid?: readonly ItOverlayBoundsSource[],
): boolean {
  const layer = ensureItOverlayLayer();
  if (!bubble.parentNode) {
    layer.appendChild(bubble);
  }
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
  if (!pos) return false;
  bubble.style.left = `${pos.leftPct}%`;
  bubble.style.top = `${pos.topPct}%`;
  bubble.setAttribute("data-it-ready", "true");
  return true;
}

function scheduleAutoHide(seq: number, durationMs: number | null): void {
  clearAutoHideTimer();
  if (durationMs === null || durationMs <= 0) return;
  pendingAutoHideTimer = setTimeout(() => {
    pendingAutoHideTimer = null;
    if (activeState && activeState.seq === seq) {
      dismissItTooltip();
    }
  }, durationMs);
}

function showTooltipNow(
  owner: symbol,
  target: HTMLElement,
  getText: () => string,
  placement: ItTooltipPlacement,
  multiline: boolean,
  bounds: ItOverlayBoundsSource | undefined,
  avoid: readonly ItOverlayBoundsSource[] | undefined,
  autoHideMs: number | null,
): void {
  if (!tooltipConfig.enabled) {
    dismissItTooltip();
    return;
  }
  const value = getText().trim();
  if (!value || !target.isConnected) {
    dismissItTooltip();
    return;
  }
  dismissItTooltip();
  const seq = nextTooltipSeq();

  if (hasItTooltipHost() && hostAdapter) {
    const payload = buildHostPayload(seq, target, value, multiline, placement);
    const result = hostAdapter.show(payload);
    if (result !== false) {
      activeState = { owner, seq, target, bubble: null, viaHost: true, getText, placement, multiline, bounds, avoid };
      bindGlobalListeners();
      scheduleAutoHide(seq, autoHideMs);
      return;
    }
  }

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

  if (!positionDomBubble(bubble, target, placement, bounds, avoid)) {
    bubble.remove();
    return;
  }
  activeState = { owner, seq, target, bubble, viaHost: false, getText, placement, multiline, bounds, avoid };
  bindGlobalListeners();
  scheduleAutoHide(seq, autoHideMs);
}

export function refreshItTooltip(target?: HTMLElement): void {
  if (!activeState) return;
  if (target && activeState.target !== target) return;
  if (!tooltipConfig.enabled || !activeState.target.isConnected) {
    dismissItTooltip();
    return;
  }
  const nextText = activeState.getText().trim();
  if (!nextText) {
    dismissItTooltip();
    return;
  }
  if (activeState.viaHost && hostAdapter) {
    const payload = buildHostPayload(
      activeState.seq,
      activeState.target,
      nextText,
      activeState.multiline,
      activeState.placement,
    );
    void hostAdapter.show(payload);
    return;
  }
  if (activeState.bubble) {
    activeState.bubble.textContent = nextText;
    if (!positionDomBubble(activeState.bubble, activeState.target, activeState.placement, activeState.bounds, activeState.avoid)) {
      dismissItTooltip();
    }
  }
}

export function attachItTooltip(
  target: HTMLElement,
  text: string | (() => string),
  options?: ItTooltipOptions,
): () => void {
  const existing = attachedDisposers.get(target);
  if (existing) existing();

  const owner = Symbol("it-tooltip");
  const getText = typeof text === "function" ? text : (): string => text;
  const placement: ItTooltipPlacement = options?.placement ?? "auto";
  const multiline = options?.multiline ?? false;
  const bounds = options?.bounds;
  const avoid = options?.avoid;
  let pointerDown = false;
  let suppressed = false;

  const resolveShowDelay = (): number => clampDelayMs(options?.showDelayMs, tooltipConfig.showDelayMs);
  const resolveHideDelay = (): number => clampDelayMs(options?.hideDelayMs, tooltipConfig.hideDelayMs);
  const resolveAutoHide = (): number | null => clampOptionalDurationMs(options?.autoHideMs, tooltipConfig.autoHideMs);

  const closeIfOwner = (): void => {
    clearShowTimer();
    clearHideTimer();
    if (activeState && activeState.owner === owner) {
      dismissItTooltip();
    }
  };

  const scheduleCloseIfOwner = (): void => {
    clearShowTimer();
    const delay = resolveHideDelay();
    if (delay <= 0) {
      closeIfOwner();
      return;
    }
    clearHideTimer();
    pendingHideTimer = setTimeout(() => {
      pendingHideTimer = null;
      if (activeState && activeState.owner === owner) {
        dismissItTooltip();
      }
    }, delay);
  };

  const triggerShow = (): void => {
    clearHideTimer();
    if (!tooltipConfig.enabled) return;
    const delay = resolveShowDelay();
    if (delay <= 0) {
      clearShowTimer();
      showTooltipNow(owner, target, getText, placement, multiline, bounds, avoid, resolveAutoHide());
      return;
    }
    clearShowTimer();
    pendingShowTimer = setTimeout(() => {
      pendingShowTimer = null;
      showTooltipNow(owner, target, getText, placement, multiline, bounds, avoid, resolveAutoHide());
    }, delay);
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
    triggerShow();
  };
  const onMouseLeave = (): void => {
    suppressed = false;
    pointerDown = false;
    scheduleCloseIfOwner();
  };
  const onFocusIn = (): void => {
    if (!pointerDown && !suppressed) triggerShow();
  };
  const onFocusOut = (): void => {
    suppressed = false;
    pointerDown = false;
    scheduleCloseIfOwner();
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

  const dispose = (): void => {
    target.removeEventListener("pointerdown", onPointerDown);
    target.removeEventListener("pointerup", onPointerUp);
    target.removeEventListener("pointercancel", onPointerCancel);
    target.removeEventListener("click", onClick);
    target.removeEventListener("mouseenter", onMouseEnter);
    target.removeEventListener("mouseleave", onMouseLeave);
    target.removeEventListener("focusin", onFocusIn);
    target.removeEventListener("focusout", onFocusOut);
    target.removeEventListener("keydown", onKeyDown);
    if (attachedDisposers.get(target) === dispose) {
      attachedDisposers.delete(target);
    }
    closeIfOwner();
  };
  attachedDisposers.set(target, dispose);
  return dispose;
}
"#;

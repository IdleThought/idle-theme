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
  tipId: string;
  target: HTMLElement;
  bubble: HTMLSpanElement | null;
  cleanupBubble?: () => void;
  hovered: boolean;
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
let pendingShowOwner: symbol | null = null;
let pendingHideTimer: ReturnType<typeof setTimeout> | null = null;
let pendingHideOwner: symbol | null = null;
let pendingAutoHideTimer: ReturnType<typeof setTimeout> | null = null;
const attachedDisposers = new WeakMap<HTMLElement, () => void>();
function clearShowTimer(owner?: symbol): void { if (pendingShowTimer !== null && (!owner || pendingShowOwner === owner)) { clearTimeout(pendingShowTimer); pendingShowTimer = null; pendingShowOwner = null; } }
function clearHideTimer(owner?: symbol): void { if (pendingHideTimer !== null && (!owner || pendingHideOwner === owner)) { clearTimeout(pendingHideTimer); pendingHideTimer = null; pendingHideOwner = null; } }
function clearAutoHideTimer(): void { if (pendingAutoHideTimer !== null) { clearTimeout(pendingAutoHideTimer); pendingAutoHideTimer = null; } }
function handleGlobalKeydown(evt: KeyboardEvent): void { if (evt.key === "Escape") dismissItTooltip(); }
function handleGlobalScroll(evt: Event): void {
  if (!activeState) return;
  const t = evt.target;
  if (t === window || t === document || (t instanceof Node && t.contains(activeState.target))) dismissItTooltip();
}
function handleGlobalPointerdown(evt: PointerEvent): void {
  if (activeState?.bubble && evt.target instanceof Node && activeState.bubble.contains(evt.target)) return;
  dismissItTooltip();
}
function handleGlobalPointermove(): void { if (activeState && !activeState.target.isConnected) dismissItTooltip(); }
function handleGlobalResize(): void { dismissItTooltip(); }
function handleGlobalBlur(): void { dismissItTooltip(); }
function handleVisibilityChange(): void { if (typeof document !== "undefined" && document.hidden) dismissItTooltip(); }
function bindGlobalListeners(): void {
  if (listenersBound || typeof document === "undefined") return;
  document.addEventListener("keydown", handleGlobalKeydown, true);
  window.addEventListener("scroll", handleGlobalScroll, { capture: true, passive: true });
  document.addEventListener("pointerdown", handleGlobalPointerdown, true);
  document.addEventListener("pointermove", handleGlobalPointermove, { capture: true, passive: true });
  window.addEventListener("resize", handleGlobalResize, { capture: true, passive: true });
  window.addEventListener("blur", handleGlobalBlur);
  document.addEventListener("visibilitychange", handleVisibilityChange);
  listenersBound = true;
}
function unbindGlobalListeners(): void {
  if (!listenersBound || typeof document === "undefined") return;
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
  clearShowTimer(); clearHideTimer(); clearAutoHideTimer();
  if (!activeState) { unbindGlobalListeners(); return; }
  const prev = activeState; activeState = null;
  removeDescribedBy(prev.target, prev.tipId);
  prev.cleanupBubble?.();
  if (prev.bubble) prev.bubble.remove();
  if (prev.viaHost && hostAdapter) void hostAdapter.hide(prev.seq);
  unbindGlobalListeners();
}
export function disposeItTooltip(target: HTMLElement): void {
  attachedDisposers.get(target)?.();
}
function positionDomBubble(
  bubble: HTMLSpanElement, target: HTMLElement, placement: ItTooltipPlacement,
  bounds?: ItOverlayBoundsSource, avoid?: readonly ItOverlayBoundsSource[],
): boolean {
  const layer = ensureItOverlayLayer();
  if (!bubble.parentNode) layer.appendChild(bubble);
  const resolved = resolveLogicalPlacement(target, placement);
  const layerRect = layer.getBoundingClientRect();
  const triggerRect = target.getBoundingClientRect();
  const boundsRect = resolveItOverlayBoundsRect(layerRect, target, bounds);
  const avoidRects = collectItOverlayAvoidRects(layerRect, target, avoid);
  applyItOverlayBoundsVars(bubble, boundsRect, layerRect);
  const pos = computeItAnchoredOverlayPosition(
    triggerRect, bubble.getBoundingClientRect(), layerRect, boundsRect, avoidRects, resolved, false,
  );
  if (!pos) return false;
  const left = `${pos.leftPct}%`;
  const top = `${pos.topPct}%`;
  if (bubble.style.left !== left) bubble.style.left = left;
  if (bubble.style.top !== top) bubble.style.top = top;
  const finalPlacement = pos.topPct < (triggerRect.top - layerRect.top) / Math.max(1, layerRect.height) * 100 ? "top" : "bottom";
  bubble.setAttribute("data-it-placement", resolved === "left" || resolved === "right" ? resolved : finalPlacement);
  bubble.setAttribute("data-it-ready", "true");
  return true;
}
function scheduleAutoHide(seq: number, durationMs: number | null): void {
  clearAutoHideTimer();
  if (durationMs === null || durationMs <= 0) return;
  pendingAutoHideTimer = setTimeout(() => {
    pendingAutoHideTimer = null;
    if (activeState && activeState.seq === seq) {
      if (activeState.hovered || document.activeElement === activeState.target) scheduleAutoHide(seq, durationMs);
      else dismissItTooltip();
    }
  }, durationMs);
}
function renderDomTooltip(
  owner: symbol, seq: number, tipId: string, target: HTMLElement, value: string,
  getText: () => string, placement: ItTooltipPlacement, multiline: boolean,
  bounds: ItOverlayBoundsSource | undefined, avoid: readonly ItOverlayBoundsSource[] | undefined,
  autoHideMs: number | null,
): void {
  const layer = ensureItOverlayLayer();
  const bubble = document.createElement("span");
  bubble.id = tipId;
  bubble.className = multiline ? "it-tooltip is-multiline" : "it-tooltip";
  bubble.setAttribute("role", "tooltip");
  bubble.setAttribute("data-it-ready", "false");
  bubble.textContent = value;
  bubble.style.left = "0%";
  bubble.style.top = "0%";
  layer.appendChild(bubble);
  if (!positionDomBubble(bubble, target, placement, bounds, avoid)) { bubble.remove(); dismissItTooltip(); return; }
  addDescribedBy(target, tipId);
  const state: ActiveTooltipState = { owner, seq, tipId, target, bubble, hovered: false, viaHost: false, getText, placement, multiline, bounds, avoid };
  const onBubbleEnter = (): void => { state.hovered = true; clearHideTimer(owner); };
  const onBubbleLeave = (): void => {
    state.hovered = false;
    clearHideTimer();
    const delay = clampDelayMs(undefined, tooltipConfig.hideDelayMs);
    if (delay <= 0) { if (activeState === state && !state.hovered) dismissItTooltip(); return; }
    pendingHideOwner = owner;
    pendingHideTimer = setTimeout(() => { pendingHideTimer = null; pendingHideOwner = null; if (activeState === state && !state.hovered) dismissItTooltip(); }, delay);
  };
  bubble.addEventListener("pointerenter", onBubbleEnter);
  bubble.addEventListener("pointerleave", onBubbleLeave);
  state.cleanupBubble = (): void => {
    bubble.removeEventListener("pointerenter", onBubbleEnter);
    bubble.removeEventListener("pointerleave", onBubbleLeave);
  };
  activeState = state;
  bindGlobalListeners();
  scheduleAutoHide(seq, autoHideMs);
}
function showTooltipNow(
  owner: symbol, target: HTMLElement, getText: () => string, placement: ItTooltipPlacement, multiline: boolean,
  bounds: ItOverlayBoundsSource | undefined, avoid: readonly ItOverlayBoundsSource[] | undefined, autoHideMs: number | null,
): void {
  if (typeof document === "undefined" || !tooltipConfig.enabled) { dismissItTooltip(); return; }
  const value = getText().trim();
  if (!value || !target.isConnected) { dismissItTooltip(); return; }
  dismissItTooltip();
  const seq = nextTooltipSeq();
  const tipId = `it-tooltip-${seq}`;
  if (hasItTooltipHost() && hostAdapter) {
    const payload = buildHostPayload(seq, target, value, multiline, resolveLogicalPlacement(target, placement));
    try {
      const result = hostAdapter.show(payload);
      if (result !== false) {
        addDescribedBy(target, tipId);
        activeState = { owner, seq, tipId, target, bubble: null, hovered: false, viaHost: true, getText, placement, multiline, bounds, avoid };
        bindGlobalListeners();
        scheduleAutoHide(seq, autoHideMs);
        if (result instanceof Promise) {
          void result.then((ok) => {
            if (ok === false && activeState?.seq === seq && target.isConnected && tooltipConfig.enabled) renderDomTooltip(owner, seq, tipId, target, value, getText, placement, multiline, bounds, avoid, autoHideMs);
          }).catch(() => {
            if (activeState?.seq === seq && target.isConnected && tooltipConfig.enabled) renderDomTooltip(owner, seq, tipId, target, value, getText, placement, multiline, bounds, avoid, autoHideMs);
          });
        }
        return;
      }
    } catch { /* fall back to DOM bubble */ }
  }
  renderDomTooltip(owner, seq, tipId, target, value, getText, placement, multiline, bounds, avoid, autoHideMs);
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
    if (activeState.bubble.textContent !== nextText) activeState.bubble.textContent = nextText;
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
    clearShowTimer(owner); clearHideTimer(owner);
    if (activeState && activeState.owner === owner) dismissItTooltip();
  };
  const scheduleCloseIfOwner = (): void => {
    clearShowTimer(owner);
    const delay = resolveHideDelay();
    clearHideTimer(owner);
    if (delay <= 0) { if (activeState && activeState.owner === owner && !activeState.hovered) dismissItTooltip(); return; }
    pendingHideOwner = owner;
    pendingHideTimer = setTimeout(() => {
      pendingHideTimer = null; pendingHideOwner = null;
      if (activeState && activeState.owner === owner && !activeState.hovered) dismissItTooltip();
    }, delay);
  };
  const triggerShow = (): void => {
    clearHideTimer(owner);
    if (!tooltipConfig.enabled) return;
    const delay = resolveShowDelay();
    clearShowTimer();
    if (delay <= 0) { showTooltipNow(owner, target, getText, placement, multiline, bounds, avoid, resolveAutoHide()); return; }
    pendingShowOwner = owner;
    pendingShowTimer = setTimeout(() => {
      pendingShowTimer = null; pendingShowOwner = null;
      showTooltipNow(owner, target, getText, placement, multiline, bounds, avoid, resolveAutoHide());
    }, delay);
  };
  const onPointerDown = (): void => { pointerDown = true; suppressed = true; closeIfOwner(); };
  const onPointerUp = (): void => { pointerDown = false; };
  const onPointerCancel = (): void => { pointerDown = false; };
  const onClick = (): void => { suppressed = true; closeIfOwner(); };
  const onPointerEnter = (evt: PointerEvent): void => { if (evt.pointerType === "touch") return; suppressed = false; triggerShow(); };
  const onPointerLeave = (evt: PointerEvent): void => { if (evt.pointerType === "touch") return; suppressed = false; pointerDown = false; scheduleCloseIfOwner(); };
  const onFocusIn = (): void => { if (!pointerDown && !suppressed) triggerShow(); };
  const onFocusOut = (): void => { suppressed = false; pointerDown = false; scheduleCloseIfOwner(); };
  const onKeyDown = (evt: KeyboardEvent): void => { if (evt.key === "Escape") { suppressed = true; closeIfOwner(); } };
  target.addEventListener("pointerdown", onPointerDown);
  target.addEventListener("pointerup", onPointerUp);
  target.addEventListener("pointercancel", onPointerCancel);
  target.addEventListener("click", onClick);
  target.addEventListener("pointerenter", onPointerEnter);
  target.addEventListener("pointerleave", onPointerLeave);
  target.addEventListener("focusin", onFocusIn);
  target.addEventListener("focusout", onFocusOut);
  target.addEventListener("keydown", onKeyDown);
  const dispose = (): void => {
    target.removeEventListener("pointerdown", onPointerDown);
    target.removeEventListener("pointerup", onPointerUp);
    target.removeEventListener("pointercancel", onPointerCancel);
    target.removeEventListener("click", onClick);
    target.removeEventListener("pointerenter", onPointerEnter);
    target.removeEventListener("pointerleave", onPointerLeave);
    target.removeEventListener("focusin", onFocusIn);
    target.removeEventListener("focusout", onFocusOut);
    target.removeEventListener("keydown", onKeyDown);
    if (attachedDisposers.get(target) === dispose) attachedDisposers.delete(target);
    closeIfOwner();
  };
  attachedDisposers.set(target, dispose);
  return dispose;
}
"#;

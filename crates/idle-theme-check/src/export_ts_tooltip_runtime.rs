//! Centralized TS tooltip configuration, native topmost host bridge, and runtime state helpers.

pub(crate) const TOOLTIP_CONFIG_HOST_TS: &str = r#"export type ItTooltipPlacement = "auto" | "top" | "bottom" | "left" | "right" | "start" | "end";

export interface ItTooltipConfig {
  enabled: boolean;
  showDelayMs: number;
  hideDelayMs: number;
  autoHideMs: number | null;
  maxWidthPx: number;
  multilineMaxWidthPx: number;
}

export interface ItTooltipHostPayload {
  seq: number;
  text: string;
  multiline: boolean;
  placement: ItTooltipPlacement;
  anchorRect: ItOverlayRect;
  viewport: { width: number; height: number };
  maxWidthPx: number;
}

export interface ItTooltipHostAdapter {
  show: (payload: ItTooltipHostPayload) => boolean | void | Promise<boolean | void>;
  hide: (seq: number) => void | Promise<void>;
  isAvailable?: () => boolean;
}

export interface ItTooltipOptions {
  placement?: ItTooltipPlacement;
  multiline?: boolean;
  bounds?: ItOverlayBoundsSource;
  avoid?: readonly ItOverlayBoundsSource[];
  showDelayMs?: number;
  hideDelayMs?: number;
  autoHideMs?: number | null;
}

export interface ItTooltipMeasuredSize {
  width: number;
  height: number;
}

export const IT_TOOLTIP_HOST_SHADOW_PAD = 12;
export const IT_TOOLTIP_HOST_SLACK = 8;
export const IT_TOOLTIP_HOST_STAGING_WIDTH = 768;
export const IT_TOOLTIP_HOST_STAGING_HEIGHT = 480;

const MIN_TOOLTIP_MAX_W = 160;
const MAX_TOOLTIP_MAX_W = 720;

export const DEFAULT_IT_TOOLTIP_CONFIG: Readonly<ItTooltipConfig> = Object.freeze({
  enabled: true,
  showDelayMs: 250,
  hideDelayMs: 120,
  autoHideMs: null,
  maxWidthPx: 320,
  multilineMaxWidthPx: 460,
});

let tooltipConfig: ItTooltipConfig = { ...DEFAULT_IT_TOOLTIP_CONFIG };
let hostAdapter: ItTooltipHostAdapter | null = null;
let tooltipSeq = 0;

function clampTooltipWidth(value: number, fallback: number): number {
  if (!Number.isFinite(value)) return fallback;
  return Math.min(MAX_TOOLTIP_MAX_W, Math.max(MIN_TOOLTIP_MAX_W, Math.round(value)));
}

function clampDelayMs(value: number | undefined, fallback: number): number {
  if (value === undefined || !Number.isFinite(value)) return fallback;
  return Math.max(0, Math.round(value));
}

function clampOptionalDurationMs(value: number | null | undefined, fallback: number | null): number | null {
  if (value === undefined) return fallback;
  if (value === null || !Number.isFinite(value) || value <= 0) return null;
  return Math.round(value);
}

function applyTooltipConfigCssVars(): void {
  if (typeof document === "undefined" || !document.documentElement?.style) return;
  const rootStyle = document.documentElement.style;
  const maxW = `${tooltipConfig.maxWidthPx}px`;
  const multiW = `${tooltipConfig.multilineMaxWidthPx}px`;
  if (rootStyle.getPropertyValue("--it-tooltip-max-w") !== maxW) {
    rootStyle.setProperty("--it-tooltip-max-w", maxW);
  }
  if (rootStyle.getPropertyValue("--it-tooltip-multiline-max-w") !== multiW) {
    rootStyle.setProperty("--it-tooltip-multiline-max-w", multiW);
  }
}

export function getItTooltipConfig(): ItTooltipConfig {
  return { ...tooltipConfig };
}

export function configureItTooltips(patch: Partial<ItTooltipConfig>): ItTooltipConfig {
  tooltipConfig = {
    enabled: patch.enabled ?? tooltipConfig.enabled,
    showDelayMs: clampDelayMs(patch.showDelayMs, tooltipConfig.showDelayMs),
    hideDelayMs: clampDelayMs(patch.hideDelayMs, tooltipConfig.hideDelayMs),
    autoHideMs: clampOptionalDurationMs(patch.autoHideMs, tooltipConfig.autoHideMs),
    maxWidthPx: clampTooltipWidth(patch.maxWidthPx ?? tooltipConfig.maxWidthPx, DEFAULT_IT_TOOLTIP_CONFIG.maxWidthPx),
    multilineMaxWidthPx: clampTooltipWidth(
      patch.multilineMaxWidthPx ?? tooltipConfig.multilineMaxWidthPx,
      DEFAULT_IT_TOOLTIP_CONFIG.multilineMaxWidthPx,
    ),
  };
  applyTooltipConfigCssVars();
  if (!tooltipConfig.enabled) {
    dismissItTooltip();
  }
  return getItTooltipConfig();
}

export function resetItTooltipConfig(): ItTooltipConfig {
  tooltipConfig = { ...DEFAULT_IT_TOOLTIP_CONFIG };
  applyTooltipConfigCssVars();
  return getItTooltipConfig();
}

export function hasItTooltipHost(): boolean {
  if (!hostAdapter) return false;
  return hostAdapter.isAvailable ? hostAdapter.isAvailable() : true;
}

export function registerItTooltipHost(adapter: ItTooltipHostAdapter | null): () => void {
  if (hostAdapter && hostAdapter !== adapter) {
    dismissItTooltip();
  }
  hostAdapter = adapter;
  return (): void => {
    if (hostAdapter === adapter) {
      dismissItTooltip();
      hostAdapter = null;
    }
  };
}

function nextTooltipSeq(): number {
  tooltipSeq += 1;
  return tooltipSeq;
}

export function measureItTooltipBubble(bubble: HTMLElement): ItTooltipMeasuredSize {
  const rect = bubble.getBoundingClientRect();
  const rw = Number.isFinite(rect.width) ? rect.width : 0;
  const rh = Number.isFinite(rect.height) ? rect.height : 0;
  const sw = Number.isFinite(bubble.scrollWidth) ? bubble.scrollWidth : 0;
  const sh = Number.isFinite(bubble.scrollHeight) ? bubble.scrollHeight : 0;
  const bx =
    Number.isFinite(bubble.offsetWidth) && Number.isFinite(bubble.clientWidth)
      ? Math.max(0, bubble.offsetWidth - bubble.clientWidth)
      : 0;
  const by =
    Number.isFinite(bubble.offsetHeight) && Number.isFinite(bubble.clientHeight)
      ? Math.max(0, bubble.offsetHeight - bubble.clientHeight)
      : 0;
  return {
    width: Math.max(1, Math.ceil(Math.max(rw, sw + bx))),
    height: Math.max(1, Math.ceil(Math.max(rh, sh + by))),
  };
}

function buildHostPayload(
  seq: number,
  target: HTMLElement,
  text: string,
  multiline: boolean,
  placement: ItTooltipPlacement,
): ItTooltipHostPayload {
  const rect = target.getBoundingClientRect();
  return {
    seq,
    text,
    multiline,
    placement,
    anchorRect: {
      left: Number.isFinite(rect.left) ? rect.left : 0,
      top: Number.isFinite(rect.top) ? rect.top : 0,
      width: Number.isFinite(rect.width) ? rect.width : 0,
      height: Number.isFinite(rect.height) ? rect.height : 0,
    },
    viewport: {
      width: typeof window !== "undefined" && Number.isFinite(window.innerWidth) ? window.innerWidth : 0,
      height: typeof window !== "undefined" && Number.isFinite(window.innerHeight) ? window.innerHeight : 0,
    },
    maxWidthPx: multiline ? tooltipConfig.multilineMaxWidthPx : tooltipConfig.maxWidthPx,
  };
}

function resolveLogicalPlacement(target: HTMLElement, placement: ItTooltipPlacement): "auto" | "top" | "bottom" | "left" | "right" {
  if (placement === "auto" || placement === "top" || placement === "bottom") return placement;
  const rtl = typeof getComputedStyle === "function" && getComputedStyle(target).direction === "rtl";
  if (placement === "start") return rtl ? "right" : "left";
  if (placement === "end") return rtl ? "left" : "right";
  if (rtl && placement === "left") return "right";
  if (rtl && placement === "right") return "left";
  return placement;
}

function addDescribedBy(el: HTMLElement, id: string): void {
  const tokens = (el.getAttribute("aria-describedby") ?? "").split(/\s+/).filter(Boolean);
  if (!tokens.includes(id)) {
    tokens.push(id);
    el.setAttribute("aria-describedby", tokens.join(" "));
  }
}

function removeDescribedBy(el: HTMLElement, id: string): void {
  const tokens = (el.getAttribute("aria-describedby") ?? "").split(/\s+/).filter((t) => t && t !== id);
  if (tokens.length > 0) el.setAttribute("aria-describedby", tokens.join(" "));
  else el.removeAttribute("aria-describedby");
}
"#;

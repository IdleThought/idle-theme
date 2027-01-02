//! Shared zero-dependency overlay boundary clamping, avoid-zone, and positioning helpers for TS.

pub(crate) const OVERLAY_GEOM_TS: &str = r#"export interface ItOverlayRect {
  left: number;
  top: number;
  width: number;
  height: number;
}

export type ItOverlayBoundsSource =
  | Element
  | ItOverlayRect
  | (() => Element | ItOverlayRect | null | undefined)
  | null;

export interface ItOverlayBoundsOptions {
  bounds?: ItOverlayBoundsSource;
  avoid?: readonly ItOverlayBoundsSource[];
}

export const IT_OVERLAY_GAP = 6;
export const IT_OVERLAY_MARGIN = 8;

let overlayLayerEl: HTMLDivElement | null = null;

function roundOverlayPct(value: number): number {
  if (!Number.isFinite(value)) return 0;
  return Math.round(Math.min(100, Math.max(0, value)) * 1000) / 1000;
}

function isRectElement(value: unknown): value is Element {
  return value !== null && typeof value === "object" && typeof (value as { getBoundingClientRect?: unknown }).getBoundingClientRect === "function";
}

function readOverlayAttr(el: Element, attr: string, camel: string): string | null {
  const raw = typeof el.getAttribute === "function" ? el.getAttribute(attr) : null;
  if (raw !== null && raw !== undefined) return raw;
  const ds = (el as HTMLElement).dataset;
  if (ds && camel in ds) {
    const val = ds[camel];
    return val === undefined ? null : String(val);
  }
  return null;
}

function normalizeOverlayRect(raw: { left?: number; top?: number; width?: number; height?: number }): ItOverlayRect | null {
  const left = Number(raw.left);
  const top = Number(raw.top);
  const width = Number(raw.width);
  const height = Number(raw.height);
  if (!Number.isFinite(left) || !Number.isFinite(top) || !Number.isFinite(width) || !Number.isFinite(height) || width <= 1 || height <= 1) return null;
  return { left, top, width, height };
}

function intersectOverlayRects(a: ItOverlayRect, b: ItOverlayRect): ItOverlayRect | null {
  const left = Math.max(a.left, b.left);
  const top = Math.max(a.top, b.top);
  const right = Math.min(a.left + a.width, b.left + b.width);
  const bottom = Math.min(a.top + a.height, b.top + b.height);
  if (right - left <= 1 || bottom - top <= 1) return null;
  return { left, top, width: right - left, height: bottom - top };
}

function unwrapBoundsSource(
  source: ItOverlayBoundsSource | undefined,
): Element | ItOverlayRect | null {
  if (source === undefined || source === null) return null;
  const val = typeof source === "function" ? source() : source;
  return val ?? null;
}

function sourceToRect(source: ItOverlayBoundsSource | undefined): ItOverlayRect | null {
  const val = unwrapBoundsSource(source);
  if (!val) return null;
  return normalizeOverlayRect(isRectElement(val) ? val.getBoundingClientRect() : val);
}

export function ensureItOverlayLayer(): HTMLDivElement {
  if (overlayLayerEl && overlayLayerEl.isConnected) {
    return overlayLayerEl;
  }
  const existing = document.querySelector(".it-tooltip-layer");
  if (existing && typeof (existing as Element).appendChild === "function") {
    overlayLayerEl = existing as HTMLDivElement;
    return overlayLayerEl;
  }
  const created = document.createElement("div");
  created.className = "it-tooltip-layer";
  document.body.appendChild(created);
  overlayLayerEl = created;
  return created;
}

export function resolveItOverlayBoundsElement(
  anchor?: Node | null,
  explicit?: ItOverlayBoundsSource,
): Element | null {
  if (explicit !== undefined) {
    const val = unwrapBoundsSource(explicit);
    return isRectElement(val) ? val : null;
  }
  let cur: Node | null = anchor ?? null;
  while (cur) {
    if (isRectElement(cur)) {
      const flag = readOverlayAttr(cur, "data-it-overlay-bounds", "itOverlayBounds");
      if (flag !== null) {
        return flag === "false" ? null : cur;
      }
    }
    cur = (cur as HTMLElement).parentElement ?? null;
  }
  return null;
}

export function resolveItOverlayBoundsRect(
  layerRect: ItOverlayRect,
  anchor?: Node | null,
  explicit?: ItOverlayBoundsSource,
): ItOverlayRect {
  if (explicit === null) return layerRect;
  const candidate =
    explicit !== undefined
      ? sourceToRect(explicit)
      : (() => {
          const el = resolveItOverlayBoundsElement(anchor, undefined);
          return el ? normalizeOverlayRect(el.getBoundingClientRect()) : null;
        })();
  if (!candidate) return layerRect;
  return intersectOverlayRects(candidate, layerRect) ?? layerRect;
}

export function collectItOverlayAvoidRects(
  layerRect: ItOverlayRect,
  anchor?: Node | null,
  explicitAvoid?: readonly ItOverlayBoundsSource[],
): ItOverlayRect[] {
  const out: ItOverlayRect[] = [];
  if (explicitAvoid) {
    for (const src of explicitAvoid) {
      const val = unwrapBoundsSource(src);
      if (isRectElement(val) && anchor && typeof val.contains === "function" && val.contains(anchor)) continue;
      const r = val ? normalizeOverlayRect(isRectElement(val) ? val.getBoundingClientRect() : val) : null;
      const clipped = r ? intersectOverlayRects(r, layerRect) : null;
      if (clipped) out.push(clipped);
    }
  }
  if (typeof document.querySelectorAll === "function") {
    const nodes = document.querySelectorAll('[data-it-overlay-avoid="true"]');
    for (let i = 0; i < nodes.length; i += 1) {
      const node = nodes[i];
      if (!isRectElement(node)) continue;
      if (anchor && typeof node.contains === "function" && node.contains(anchor)) continue;
      const rect = normalizeOverlayRect(node.getBoundingClientRect());
      const clipped = rect ? intersectOverlayRects(rect, layerRect) : null;
      if (clipped) out.push(clipped);
    }
  }
  return out;
}

export function applyItOverlayBoundsVars(
  surface: HTMLElement,
  bounds: ItOverlayRect,
  layerRect: ItOverlayRect,
  margin = IT_OVERLAY_MARGIN,
): void {
  if (!Number.isFinite(layerRect.width) || !Number.isFinite(layerRect.height)) return;
  if (layerRect.width <= 1 || layerRect.height <= 1) return;
  const availW = Math.max(0, bounds.width - 2 * margin);
  const availH = Math.max(0, bounds.height - 2 * margin);
  const nextW = availW < layerRect.width - 2 * margin - 0.5 ? `${roundOverlayPct((availW / layerRect.width) * 100)}%` : "";
  if (surface.style.getPropertyValue("--it-overlay-max-w") !== nextW) {
    if (nextW) surface.style.setProperty("--it-overlay-max-w", nextW);
    else surface.style.removeProperty("--it-overlay-max-w");
  }
  const nextH = availH < layerRect.height - 2 * margin - 0.5 ? `${roundOverlayPct((availH / layerRect.height) * 100)}%` : "";
  if (surface.style.getPropertyValue("--it-overlay-max-h") !== nextH) {
    if (nextH) surface.style.setProperty("--it-overlay-max-h", nextH);
    else surface.style.removeProperty("--it-overlay-max-h");
  }
}

function overlapArea(a: ItOverlayRect, b: ItOverlayRect): number {
  const w = Math.min(a.left + a.width, b.left + b.width) - Math.max(a.left, b.left);
  const h = Math.min(a.top + a.height, b.top + b.height) - Math.max(a.top, b.top);
  return w > 0 && h > 0 ? w * h : 0;
}

function totalAvoidOverlap(rect: ItOverlayRect, avoidRects: readonly ItOverlayRect[]): number {
  let sum = 0;
  for (const a of avoidRects) sum += overlapArea(rect, a);
  return sum;
}

function safeSubRects(bounds: ItOverlayRect, avoid: ItOverlayRect, ow: number, oh: number): ItOverlayRect[] {
  const bRight = bounds.left + bounds.width;
  const bBottom = bounds.top + bounds.height;
  const aRight = avoid.left + avoid.width;
  const aBottom = avoid.top + avoid.height;
  return [
    { left: aRight, top: bounds.top, width: bRight - aRight, height: bounds.height },
    { left: bounds.left, top: bounds.top, width: avoid.left - bounds.left, height: bounds.height },
    { left: bounds.left, top: bounds.top, width: bounds.width, height: avoid.top - bounds.top },
    { left: bounds.left, top: aBottom, width: bounds.width, height: bBottom - aBottom },
  ].filter((c) => c.width >= ow && c.height >= oh);
}

function clampCoord(val: number, min: number, max: number): number {
  return Math.min(max, Math.max(min, val));
}

function toLayerPct(x: number, y: number, layerRect: ItOverlayRect): { leftPct: number; topPct: number } {
  return {
    leftPct: roundOverlayPct(((x - layerRect.left) / layerRect.width) * 100),
    topPct: roundOverlayPct(((y - layerRect.top) / layerRect.height) * 100),
  };
}

function placeAnchoredInBox(
  trigger: ItOverlayRect,
  ow: number,
  oh: number,
  box: ItOverlayRect,
  placement: ItTooltipPlacement,
  preferBelowWhenAuto: boolean,
): { x: number; y: number } {
  const mx = Math.min(IT_OVERLAY_MARGIN, Math.max(0, (box.width - ow) * 0.5));
  const my = Math.min(IT_OVERLAY_MARGIN, Math.max(0, (box.height - oh) * 0.5));
  const minX = box.left + mx;
  const minY = box.top + my;
  const maxX = Math.max(minX, box.left + box.width - ow - mx);
  const maxY = Math.max(minY, box.top + box.height - oh - my);

  const leftX = trigger.left - ow - IT_OVERLAY_GAP;
  const rightX = trigger.left + trigger.width + IT_OVERLAY_GAP;
  const topY = trigger.top - oh - IT_OVERLAY_GAP;
  const botY = trigger.top + trigger.height + IT_OVERLAY_GAP;
  const leftFits = leftX >= minX && leftX <= maxX;
  const rightFits = rightX >= minX && rightX <= maxX;
  const topFits = topY >= minY && topY <= maxY;
  const botFits = botY >= minY && botY <= maxY;
  const centerX = trigger.left + (trigger.width - ow) * 0.5;
  const centerY = trigger.top + (trigger.height - oh) * 0.5;

  if (placement === "left" || placement === "right") {
    if (placement === "left" && (leftFits || rightFits)) {
      return { x: clampCoord(leftFits ? leftX : rightX, minX, maxX), y: clampCoord(centerY, minY, maxY) };
    }
    if (placement === "right" && (rightFits || leftFits)) {
      return { x: clampCoord(rightFits ? rightX : leftX, minX, maxX), y: clampCoord(centerY, minY, maxY) };
    }
    if (botFits || topFits) {
      return { x: clampCoord(centerX, minX, maxX), y: clampCoord(botFits ? botY : topY, minY, maxY) };
    }
    const fallbackX = placement === "left" ? leftX : rightX;
    return { x: clampCoord(fallbackX, minX, maxX), y: clampCoord(centerY, minY, maxY) };
  }

  const wantBelow = placement === "bottom" || (placement === "auto" && preferBelowWhenAuto);
  if (wantBelow) {
    if (botFits) return { x: clampCoord(centerX, minX, maxX), y: botY };
    if (topFits) return { x: clampCoord(centerX, minX, maxX), y: topY };
  } else {
    if (topFits) return { x: clampCoord(centerX, minX, maxX), y: topY };
    if (botFits) return { x: clampCoord(centerX, minX, maxX), y: botY };
  }
  if (rightFits || leftFits) {
    return { x: clampCoord(rightFits ? rightX : leftX, minX, maxX), y: clampCoord(centerY, minY, maxY) };
  }
  const spaceAbove = trigger.top - box.top;
  const spaceBelow = box.top + box.height - (trigger.top + trigger.height);
  const chosenY = wantBelow
    ? spaceBelow >= spaceAbove ? botY : topY
    : spaceAbove >= spaceBelow ? topY : botY;
  return { x: clampCoord(centerX, minX, maxX), y: clampCoord(chosenY, minY, maxY) };
}

export function computeItAnchoredOverlayPosition(
  trigger: ItOverlayRect,
  overlay: { width: number; height: number },
  layerRect: ItOverlayRect,
  bounds: ItOverlayRect,
  avoidRects: readonly ItOverlayRect[],
  placement: ItTooltipPlacement,
  preferBelowWhenAuto: boolean,
): { leftPct: number; topPct: number } | null {
  if (!Number.isFinite(layerRect.width) || !Number.isFinite(layerRect.height)) return null;
  if (layerRect.width <= 1 || layerRect.height <= 1) return null;
  const ow = Number.isFinite(overlay.width) ? Math.max(0, overlay.width) : 0;
  const oh = Number.isFinite(overlay.height) ? Math.max(0, overlay.height) : 0;
  const base = placeAnchoredInBox(trigger, ow, oh, bounds, placement, preferBelowWhenAuto);
  let best = base;
  const baseRect: ItOverlayRect = { left: base.x, top: base.y, width: ow, height: oh };
  let bestOverlap = totalAvoidOverlap(baseRect, avoidRects);
  if (bestOverlap > 0.5) {
    let bestTrigHit = overlapArea(baseRect, trigger) > 0.5;
    let bestDist = 0;
    for (const avoid of avoidRects) {
      if (overlapArea(baseRect, avoid) <= 0.5) continue;
      for (const sub of safeSubRects(bounds, avoid, ow, oh)) {
        const cand = placeAnchoredInBox(trigger, ow, oh, sub, placement, preferBelowWhenAuto);
        const cRect: ItOverlayRect = { left: cand.x, top: cand.y, width: ow, height: oh };
        const ov = totalAvoidOverlap(cRect, avoidRects);
        const trigHit = overlapArea(cRect, trigger) > 0.5;
        const dist = (cand.x - base.x) * (cand.x - base.x) + (cand.y - base.y) * (cand.y - base.y);
        const better =
          ov + 0.5 < bestOverlap ||
          (Math.abs(ov - bestOverlap) <= 0.5 &&
            ((!trigHit && bestTrigHit) ||
              (trigHit === bestTrigHit && (best === base || dist < bestDist))));
        if (better) {
          best = cand;
          bestOverlap = ov;
          bestTrigHit = trigHit;
          bestDist = dist;
        }
      }
    }
  }
  return toLayerPct(best.x, best.y, layerRect);
}

function placePointInBox(
  clientX: number,
  clientY: number,
  ow: number,
  oh: number,
  box: ItOverlayRect,
): { x: number; y: number } {
  const mx = Math.min(IT_OVERLAY_MARGIN, Math.max(0, (box.width - ow) * 0.5));
  const my = Math.min(IT_OVERLAY_MARGIN, Math.max(0, (box.height - oh) * 0.5));
  const minX = box.left + mx;
  const minY = box.top + my;
  const maxX = Math.max(minX, box.left + box.width - ow - mx);
  const maxY = Math.max(minY, box.top + box.height - oh - my);
  const bRight = box.left + box.width;
  const bBottom = box.top + box.height;
  const rawX = clientX + ow > bRight - mx && clientX - ow >= minX ? clientX - ow : clientX;
  const rawY = clientY + oh > bBottom - my && clientY - oh >= minY ? clientY - oh : clientY;
  return { x: clampCoord(rawX, minX, maxX), y: clampCoord(rawY, minY, maxY) };
}

export function computeItPointOverlayPosition(
  clientX: number,
  clientY: number,
  overlay: { width: number; height: number },
  layerRect: ItOverlayRect,
  bounds: ItOverlayRect,
  avoidRects: readonly ItOverlayRect[],
): { leftPct: number; topPct: number } | null {
  if (!Number.isFinite(layerRect.width) || !Number.isFinite(layerRect.height)) return null;
  if (layerRect.width <= 1 || layerRect.height <= 1) return null;
  const ow = Number.isFinite(overlay.width) ? Math.max(0, overlay.width) : 0;
  const oh = Number.isFinite(overlay.height) ? Math.max(0, overlay.height) : 0;
  const base = placePointInBox(clientX, clientY, ow, oh, bounds);
  let best = base;
  const baseRect: ItOverlayRect = { left: base.x, top: base.y, width: ow, height: oh };
  let bestOverlap = totalAvoidOverlap(baseRect, avoidRects);
  if (bestOverlap > 0.5) {
    let bestDist = Infinity;
    for (const avoid of avoidRects) {
      if (overlapArea(baseRect, avoid) <= 0.5) continue;
      for (const sub of safeSubRects(bounds, avoid, ow, oh)) {
        const cand = placePointInBox(clientX, clientY, ow, oh, sub);
        const cRect: ItOverlayRect = { left: cand.x, top: cand.y, width: ow, height: oh };
        const ov = totalAvoidOverlap(cRect, avoidRects);
        const dist = (cand.x - clientX) * (cand.x - clientX) + (cand.y - clientY) * (cand.y - clientY);
        const better = ov + 0.5 < bestOverlap || (Math.abs(ov - bestOverlap) <= 0.5 && dist < bestDist);
        if (better) {
          best = cand;
          bestOverlap = ov;
          bestDist = dist;
        }
      }
    }
  }
  return toLayerPct(best.x, best.y, layerRect);
}
"#;

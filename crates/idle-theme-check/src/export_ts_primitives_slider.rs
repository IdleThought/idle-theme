//! Deterministic generator for `ts/primitives.ts` (slider with value detents, label & readout).

pub(crate) const PRIMITIVES_TS_SLIDER: &str = r#"export interface ItSliderOptions extends ItTooltipAttachProps {
  label?: string;
  min?: number;
  max?: number;
  step?: number;
  value?: number;
  detentPct?: number;
  detents?: readonly number[];
  snapEpsilonPct?: number;
  unitLabel?: string;
  formatValue?: (value: number) => string;
  ariaLabel?: string;
  disabled?: boolean;
  className?: string;
  onInput?: (value: number, evt: Event) => void;
  onChange?: (value: number, evt: Event) => void;
}

export interface ItSliderHandle {
  element: HTMLDivElement;
  input: HTMLInputElement;
  setValue: (value: number) => void;
  getValue: () => number;
  setDisabled: (disabled: boolean) => void;
  destroy: () => void;
}

interface ResolvedDetent {
  pct: number;
  value: number;
}

export function snapSliderToDetent(
  value: number,
  min: number,
  max: number,
  detentPct: number,
  epsilonPct = 2.5,
): number {
  const span = max - min;
  if (!Number.isFinite(span) || span <= 0 || !Number.isFinite(value) || !Number.isFinite(detentPct)) {
    return value;
  }
  const clampedPct = Math.min(100, Math.max(0, detentPct));
  const currentPct = ((value - min) / span) * 100;
  const eps = Number.isFinite(epsilonPct) ? Math.max(0, epsilonPct) : 0;
  if (Math.abs(currentPct - clampedPct) <= eps) {
    return min + (clampedPct / 100) * span;
  }
  return value;
}

export function snapSliderToDetents(
  value: number,
  min: number,
  max: number,
  detents: readonly number[],
  epsilonPct = 2.5,
): number {
  const span = max - min;
  if (!Number.isFinite(span) || span <= 0 || !Number.isFinite(value) || detents.length === 0) {
    return value;
  }
  const currentPct = ((value - min) / span) * 100;
  const eps = Number.isFinite(epsilonPct) ? Math.max(0, epsilonPct) : 0;
  let bestVal = value;
  let bestDist = Infinity;
  for (const d of detents) {
    if (!Number.isFinite(d)) continue;
    const clampedD = Math.min(max, Math.max(min, d));
    const dPct = ((clampedD - min) / span) * 100;
    const dist = Math.abs(currentPct - dPct);
    if (dist <= eps && dist < bestDist) {
      bestDist = dist;
      bestVal = clampedD;
    }
  }
  return bestVal;
}

function resolveSliderDetents(
  min: number,
  max: number,
  detents?: readonly number[],
  detentPct?: number,
): ResolvedDetent[] {
  const span = max - min;
  if (!Number.isFinite(span) || span <= 0) return [];
  const out: ResolvedDetent[] = [];
  if (detents && detents.length > 0) {
    for (const d of detents) {
      if (!Number.isFinite(d)) continue;
      const val = Math.min(max, Math.max(min, d));
      out.push({ pct: Math.min(100, Math.max(0, ((val - min) / span) * 100)), value: val });
    }
  } else if (detentPct !== undefined && Number.isFinite(detentPct)) {
    const pct = Math.min(100, Math.max(0, detentPct));
    out.push({ pct, value: min + (pct / 100) * span });
  }
  return out;
}

export function createItSlider(options: ItSliderOptions = {}): ItSliderHandle {
  const min = options.min ?? 0;
  const max = options.max ?? 100;
  const step = options.step ?? 1;
  const unit = options.unitLabel ?? "";
  const labelText = options.label?.trim() ?? "";
  const formatFn = options.formatValue;
  const detents = resolveSliderDetents(min, max, options.detents, options.detentPct);
  const detentValues = detents.map((d) => d.value);
  const snapEpsilon = options.snapEpsilonPct ?? 2.5;

  const row = document.createElement("div");
  row.className = "it-slider-row";

  const input = document.createElement("input");
  input.type = "range";
  input.className = "it-slider";
  input.min = String(min);
  input.max = String(max);
  input.step = String(step);
  const effectiveAria = options.ariaLabel ?? (labelText || undefined);
  if (effectiveAria) input.setAttribute("aria-label", effectiveAria);
  appendExtraClasses(input, options.className);

  const detentEls: { el: HTMLSpanElement; pct: number }[] = [];
  if (detents.length > 0) {
    const wrap = document.createElement("div");
    wrap.className = "it-slider-track-wrap";
    for (const det of detents) {
      const detentEl = document.createElement("span");
      detentEl.className = "it-slider-detent";
      detentEl.style.setProperty("--it-slider-detent-pct", `${fmtPctValue(det.pct)}%`);
      detentEl.setAttribute("aria-hidden", "true");
      wrap.appendChild(detentEl);
      detentEls.push({ el: detentEl, pct: det.pct });
    }
    wrap.appendChild(input);
    row.appendChild(wrap);
  } else {
    row.appendChild(input);
  }

  let readoutEl: HTMLSpanElement | null = null;
  if (formatFn || unit) {
    readoutEl = document.createElement("span");
    readoutEl.className = "it-num";
  }

  let root: HTMLDivElement = row;
  if (labelText) {
    const field = document.createElement("div");
    field.className = "it-slider-field";
    const head = document.createElement("div");
    head.className = "it-slider-head";
    const lbl = document.createElement("span");
    lbl.className = "it-slider-label";
    lbl.textContent = labelText;
    head.appendChild(lbl);
    if (readoutEl) head.appendChild(readoutEl);
    field.appendChild(head);
    field.appendChild(row);
    root = field;
  } else if (readoutEl) {
    row.appendChild(readoutEl);
  }

  input.setAttribute("aria-valuemin", String(min));
  input.setAttribute("aria-valuemax", String(max));

  let lastVal = Number.NaN;
  let lastValueText = "";
  const syncVisual = (val: number): void => {
    const clamped = Number.isFinite(val) ? Math.min(max, Math.max(min, val)) : min;
    const valStr = String(clamped);
    const valueText = formatFn ? formatFn(clamped) : `${valStr}${unit}`;
    if (clamped === lastVal && valueText === lastValueText) return;
    lastVal = clamped;
    lastValueText = valueText;
    if (input.value !== valStr) input.value = valStr;
    input.setAttribute("aria-valuenow", valStr);
    input.setAttribute("aria-valuetext", valueText);
    const span = max - min;
    const pct = span > 0 ? Math.min(100, Math.max(0, ((clamped - min) / span) * 100)) : 0;
    input.style.setProperty("--it-slider-pct", `${fmtPctValue(pct)}%`);
    for (const det of detentEls) {
      det.el.classList.toggle("is-at-detent", Math.abs(pct - det.pct) <= 0.5);
    }
    if (readoutEl && readoutEl.textContent !== valueText) {
      readoutEl.textContent = valueText;
    }
  };

  const setDisabled = (disabled: boolean): void => {
    input.disabled = disabled;
    root.classList.toggle("is-disabled", disabled);
    if (disabled) {
      input.setAttribute("aria-disabled", "true");
    } else {
      input.removeAttribute("aria-disabled");
    }
  };

  let pointerActive = false;
  const onPointerDown = (): void => {
    if (pointerActive) return;
    pointerActive = true;
    window.addEventListener("pointerup", onPointerUp, { once: true });
    window.addEventListener("pointercancel", onPointerUp, { once: true });
  };
  const onPointerUp = (): void => {
    pointerActive = false;
    window.removeEventListener("pointerup", onPointerUp);
    window.removeEventListener("pointercancel", onPointerUp);
  };
  const parseSnapped = (): number => {
    const raw = Number(input.value);
    if (detentValues.length > 0 && pointerActive && snapEpsilon > 0) {
      return snapSliderToDetents(raw, min, max, detentValues, snapEpsilon);
    }
    return raw;
  };
  const onInput = (evt: Event): void => {
    const parsed = parseSnapped();
    syncVisual(parsed);
    options.onInput?.(parsed, evt);
  };
  const onChange = (evt: Event): void => {
    const parsed = parseSnapped();
    syncVisual(parsed);
    options.onChange?.(parsed, evt);
  };

  input.addEventListener("pointerdown", onPointerDown);
  input.addEventListener("pointerup", onPointerUp);
  input.addEventListener("pointercancel", onPointerUp);
  input.addEventListener("input", onInput);
  input.addEventListener("change", onChange);
  setDisabled(Boolean(options.disabled));
  syncVisual(options.value ?? min);
  const disposeTooltip = attachOptionalItTooltip(root, options);

  return {
    element: root,
    input,
    setValue: (val: number): void => syncVisual(val),
    getValue: (): number => Number(input.value),
    setDisabled,
    destroy: (): void => {
      disposeTooltip?.();
      input.removeEventListener("pointerdown", onPointerDown);
      input.removeEventListener("pointerup", onPointerUp);
      input.removeEventListener("pointercancel", onPointerUp);
      window.removeEventListener("pointerup", onPointerUp);
      window.removeEventListener("pointercancel", onPointerUp);
      input.removeEventListener("input", onInput);
      input.removeEventListener("change", onChange);
    },
  };
}
"#;

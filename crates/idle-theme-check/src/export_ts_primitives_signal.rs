//! Deterministic generator for `ts/primitives.ts` (part 3: level meter, slider detent, avatar, chip).

pub(crate) const PRIMITIVES_TS_SIGNAL: &str = r#"export type ItLevelMeterState = "idle" | "active" | "warn" | "hot";
export type ItLevelMeterSize = "sm" | "md" | "lg";
export type ItAvatarSize = "sm" | "md" | "lg";

export interface ItLevelMeterOptions {
  level?: number;
  threshold?: number;
  state?: ItLevelMeterState;
  size?: ItLevelMeterSize;
  ariaLabel?: string;
  className?: string;
}

export interface ItLevelMeterHandle {
  element: HTMLDivElement;
  setLevel: (level: number, state?: ItLevelMeterState) => void;
  setThreshold: (threshold?: number) => void;
  destroy: () => void;
}

export interface ItSliderOptions {
  min?: number;
  max?: number;
  step?: number;
  value?: number;
  detentPct?: number;
  snapEpsilonPct?: number;
  unitLabel?: string;
  ariaLabel?: string;
  disabled?: boolean;
  className?: string;
  onInput?: (value: number, evt: Event) => void;
}

export interface ItSliderHandle {
  element: HTMLDivElement;
  input: HTMLInputElement;
  setValue: (value: number) => void;
  getValue: () => number;
  destroy: () => void;
}

export interface ItAvatarOptions {
  initials?: string;
  icon?: IconId;
  size?: ItAvatarSize;
  signalActive?: boolean;
  muted?: boolean;
  deafened?: boolean;
  ariaLabel?: string;
  className?: string;
}

export interface ItChipOptions {
  label: string;
  avatar?: Node;
  leadingIcon?: IconId;
  trailing?: Node;
  signalActive?: boolean;
  muted?: boolean;
  deafened?: boolean;
  interactive?: boolean;
  disabled?: boolean;
  ariaLabel?: string;
  className?: string;
  onClick?: (evt: MouseEvent) => void;
}

function clampUnit(value: number): number {
  if (!Number.isFinite(value)) return 0;
  return Math.min(1, Math.max(0, value));
}

function fmtPctValue(pct: number): string {
  const clamped = Number.isFinite(pct) ? Math.min(100, Math.max(0, pct)) : 0;
  return String(Math.round(clamped * 100) / 100);
}

function fmtUnitScale(level: number): string {
  return String(Math.round(clampUnit(level) * 10000) / 10000);
}

export function resolveItLevelMeterState(level: number, threshold?: number): ItLevelMeterState {
  const norm = clampUnit(level);
  if (norm >= 0.92) return "hot";
  if (norm >= 0.78) return "warn";
  const gate = threshold !== undefined ? clampUnit(threshold) : 0;
  return norm <= 0.001 || norm < gate ? "idle" : "active";
}

export function createItLevelMeter(options: ItLevelMeterOptions = {}): ItLevelMeterHandle {
  const root = document.createElement("div");
  const size: ItLevelMeterSize = options.size ?? "md";
  let currentLevel = clampUnit(options.level ?? 0);
  let currentThreshold: number | undefined = options.threshold;
  let fixedState: ItLevelMeterState | undefined = options.state;

  root.className = `it-level-meter is-${size}`;
  root.setAttribute("role", "meter");
  root.setAttribute("aria-label", options.ariaLabel ?? "Signal level");
  root.setAttribute("aria-valuemin", "0");
  root.setAttribute("aria-valuemax", "100");
  appendExtraClasses(root, options.className);

  const fill = document.createElement("div");
  fill.className = "it-level-meter-fill";
  fill.setAttribute("aria-hidden", "true");
  root.appendChild(fill);

  let thresholdEl: HTMLSpanElement | null = null;
  const applyState = (state: ItLevelMeterState): void => {
    root.classList.remove("is-idle", "is-active", "is-warn", "is-hot");
    root.classList.add(`is-${state}`);
  };
  const syncThreshold = (next?: number): void => {
    currentThreshold = next === undefined ? undefined : clampUnit(next);
    if (currentThreshold === undefined) {
      root.style.removeProperty("--it-level-threshold-pct");
      if (thresholdEl) {
        thresholdEl.remove();
        thresholdEl = null;
      }
      return;
    }
    root.style.setProperty("--it-level-threshold-pct", `${fmtPctValue(currentThreshold * 100)}%`);
    if (!thresholdEl) {
      thresholdEl = document.createElement("span");
      thresholdEl.className = "it-level-meter-threshold";
      thresholdEl.setAttribute("aria-hidden", "true");
      root.appendChild(thresholdEl);
    }
  };
  const syncLevel = (next: number, explicitState?: ItLevelMeterState): void => {
    currentLevel = clampUnit(next);
    root.style.setProperty("--it-level-scale", fmtUnitScale(currentLevel));
    root.setAttribute("aria-valuenow", fmtPctValue(currentLevel * 100));
    applyState(explicitState ?? fixedState ?? resolveItLevelMeterState(currentLevel, currentThreshold));
  };

  syncThreshold(currentThreshold);
  syncLevel(currentLevel, fixedState);

  return {
    element: root,
    setLevel: (next: number, explicitState?: ItLevelMeterState): void => {
      fixedState = explicitState;
      syncLevel(next, explicitState);
    },
    setThreshold: (next?: number): void => {
      syncThreshold(next);
      syncLevel(currentLevel, fixedState);
    },
    destroy: (): void => {
      root.remove();
    },
  };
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

export function createItSlider(options: ItSliderOptions = {}): ItSliderHandle {
  const min = options.min ?? 0;
  const max = options.max ?? 100;
  const step = options.step ?? 1;
  const unit = options.unitLabel ?? "";
  const detentPct =
    options.detentPct !== undefined && Number.isFinite(options.detentPct)
      ? Math.min(100, Math.max(0, options.detentPct))
      : undefined;
  const snapEpsilon = options.snapEpsilonPct ?? 2.5;

  const row = document.createElement("div");
  row.className = "it-slider-row";

  const input = document.createElement("input");
  input.type = "range";
  input.className = "it-slider";
  input.min = String(min);
  input.max = String(max);
  input.step = String(step);
  if (options.ariaLabel) input.setAttribute("aria-label", options.ariaLabel);
  if (options.disabled) input.disabled = true;
  appendExtraClasses(input, options.className);

  let detentEl: HTMLSpanElement | null = null;
  if (detentPct !== undefined) {
    const wrap = document.createElement("div");
    wrap.className = "it-slider-track-wrap";
    detentEl = document.createElement("span");
    detentEl.className = "it-slider-detent";
    detentEl.style.setProperty("--it-slider-detent-pct", `${fmtPctValue(detentPct)}%`);
    detentEl.setAttribute("aria-hidden", "true");
    wrap.appendChild(detentEl);
    wrap.appendChild(input);
    row.appendChild(wrap);
  } else {
    row.appendChild(input);
  }

  let readoutEl: HTMLSpanElement | null = null;
  if (unit) {
    readoutEl = document.createElement("span");
    readoutEl.className = "it-num";
    row.appendChild(readoutEl);
  }

  const syncVisual = (val: number): void => {
    const clamped = Number.isFinite(val) ? Math.min(max, Math.max(min, val)) : min;
    const valStr = String(clamped);
    input.value = valStr;
    input.setAttribute("aria-valuemin", String(min));
    input.setAttribute("aria-valuemax", String(max));
    input.setAttribute("aria-valuenow", valStr);
    const span = max - min;
    const pct = span > 0 ? Math.min(100, Math.max(0, ((clamped - min) / span) * 100)) : 0;
    input.style.setProperty("--it-slider-pct", `${fmtPctValue(pct)}%`);
    if (detentEl && detentPct !== undefined) {
      detentEl.classList.toggle("is-at-detent", Math.abs(pct - detentPct) <= 0.5);
    }
    if (readoutEl) readoutEl.textContent = `${valStr}${unit}`;
  };

  let pointerActive = false;
  const onPointerDown = (): void => { pointerActive = true; };
  const onPointerUp = (): void => { pointerActive = false; };
  const onInput = (evt: Event): void => {
    let parsed = Number(input.value);
    if (detentPct !== undefined && pointerActive && snapEpsilon > 0) {
      parsed = snapSliderToDetent(parsed, min, max, detentPct, snapEpsilon);
    }
    syncVisual(parsed);
    options.onInput?.(parsed, evt);
  };

  input.addEventListener("pointerdown", onPointerDown);
  input.addEventListener("pointerup", onPointerUp);
  input.addEventListener("pointercancel", onPointerUp);
  input.addEventListener("input", onInput);
  syncVisual(options.value ?? min);

  return {
    element: row,
    input,
    setValue: (val: number): void => syncVisual(val),
    getValue: (): number => Number(input.value),
    destroy: (): void => {
      input.removeEventListener("pointerdown", onPointerDown);
      input.removeEventListener("pointerup", onPointerUp);
      input.removeEventListener("pointercancel", onPointerUp);
      input.removeEventListener("input", onInput);
    },
  };
}

export function createItAvatar(options: ItAvatarOptions = {}): HTMLSpanElement {
  const el = document.createElement("span");
  const size: ItAvatarSize = options.size ?? "md";
  el.className = `it-avatar is-${size}`;
  if (options.signalActive) el.classList.add("is-signal-active");
  if (options.muted) el.classList.add("is-muted");
  if (options.deafened) el.classList.add("is-deafened");
  appendExtraClasses(el, options.className);

  const label = options.ariaLabel?.trim();
  if (label) {
    el.setAttribute("role", "img");
    el.setAttribute("aria-label", label);
  } else {
    el.setAttribute("aria-hidden", "true");
  }
  if (options.icon) {
    el.appendChild(createItIcon(options.icon, size === "lg" ? "sm" : "xs"));
  } else if (options.initials) {
    el.textContent = options.initials;
  }
  return el;
}

export function createItChip(options: ItChipOptions): HTMLElement {
  const clickable = Boolean(options.interactive || options.onClick);
  const el: HTMLElement = clickable
    ? (() => {
        const btn = document.createElement("button");
        btn.type = "button";
        btn.className = "it-chip is-interactive";
        return btn;
      })()
    : document.createElement("span");
  if (!clickable) el.className = "it-chip";
  if (options.signalActive) el.classList.add("is-signal-active");
  if (options.muted) el.classList.add("is-muted");
  if (options.deafened) el.classList.add("is-deafened");
  if (options.disabled) {
    el.classList.add("is-disabled");
    el.setAttribute("aria-disabled", "true");
    if (el instanceof HTMLButtonElement) el.disabled = true;
  }
  if (options.ariaLabel) el.setAttribute("aria-label", options.ariaLabel);
  appendExtraClasses(el, options.className);

  if (options.avatar) {
    el.appendChild(options.avatar);
  } else if (options.leadingIcon) {
    el.appendChild(createItIcon(options.leadingIcon, "xs"));
  }
  const labelEl = document.createElement("span");
  labelEl.className = "it-chip-label";
  labelEl.textContent = options.label;
  el.appendChild(labelEl);

  if (options.trailing) {
    const statusEl = document.createElement("span");
    statusEl.className = "it-chip-status";
    statusEl.appendChild(options.trailing);
    el.appendChild(statusEl);
  }
  if (options.onClick) {
    el.addEventListener("click", (evt) => {
      if (!options.disabled) options.onClick?.(evt as MouseEvent);
    });
  }
  return el;
}
"#;

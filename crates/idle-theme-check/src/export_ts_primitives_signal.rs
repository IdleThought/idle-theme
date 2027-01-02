//! Deterministic generator for `ts/primitives.ts` (part 3: level meter, avatar, chip).

pub(crate) const PRIMITIVES_TS_SIGNAL: &str = r#"export type ItLevelMeterState = "idle" | "active" | "warn" | "hot";
export type ItLevelMeterSize = "sm" | "md" | "lg";
export type ItAvatarSize = "sm" | "md" | "lg";

export interface ItLevelMeterOptions extends ItTooltipAttachProps {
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

export interface ItAvatarOptions extends ItTooltipAttachProps {
  initials?: string;
  icon?: IconId;
  size?: ItAvatarSize;
  signalActive?: boolean;
  muted?: boolean;
  deafened?: boolean;
  ariaLabel?: string;
  className?: string;
}

export interface ItChipOptions extends ItTooltipAttachProps {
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
  let appliedState: ItLevelMeterState | null = null;
  let appliedScale = "";
  let appliedPct = "";
  let appliedThresholdPct = "";
  const applyState = (state: ItLevelMeterState): void => {
    if (appliedState === state) return;
    if (appliedState) root.classList.remove(`is-${appliedState}`);
    appliedState = state;
    root.classList.add(`is-${state}`);
  };
  const syncThreshold = (next?: number): void => {
    currentThreshold = next === undefined ? undefined : clampUnit(next);
    if (currentThreshold === undefined) {
      if (appliedThresholdPct) {
        appliedThresholdPct = "";
        root.style.removeProperty("--it-level-threshold-pct");
      }
      if (thresholdEl) {
        thresholdEl.remove();
        thresholdEl = null;
      }
      return;
    }
    const nextPct = `${fmtPctValue(currentThreshold * 100)}%`;
    if (appliedThresholdPct !== nextPct) {
      appliedThresholdPct = nextPct;
      root.style.setProperty("--it-level-threshold-pct", nextPct);
    }
    if (!thresholdEl) {
      thresholdEl = document.createElement("span");
      thresholdEl.className = "it-level-meter-threshold";
      thresholdEl.setAttribute("aria-hidden", "true");
      root.appendChild(thresholdEl);
    }
  };
  const syncLevel = (next: number, explicitState?: ItLevelMeterState): void => {
    currentLevel = clampUnit(next);
    const scale = fmtUnitScale(currentLevel);
    if (appliedScale !== scale) {
      appliedScale = scale;
      root.style.setProperty("--it-level-scale", scale);
    }
    const pct = fmtPctValue(currentLevel * 100);
    if (appliedPct !== pct) {
      appliedPct = pct;
      root.setAttribute("aria-valuenow", pct);
      root.setAttribute("aria-valuetext", `${pct}%`);
    }
    applyState(explicitState ?? fixedState ?? resolveItLevelMeterState(currentLevel, currentThreshold));
  };

  syncThreshold(currentThreshold);
  syncLevel(currentLevel, fixedState);
  const disposeTooltip = attachOptionalItTooltip(root, options);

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
      disposeTooltip?.();
      root.remove();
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
  attachOptionalItTooltip(el, options);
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
    if (el instanceof HTMLButtonElement) {
      el.setAttribute("aria-disabled", "true");
      el.disabled = true;
    }
  }
  if (clickable && options.ariaLabel) el.setAttribute("aria-label", options.ariaLabel);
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

  if (options.signalActive || options.muted || options.deafened || options.trailing) {
    const statusEl = document.createElement("span");
    statusEl.className = "it-chip-status";
    if (options.signalActive) {
      const bars = document.createElement("span");
      bars.className = "it-signal-bars";
      bars.setAttribute("aria-hidden", "true");
      bars.appendChild(document.createElement("span"));
      bars.appendChild(document.createElement("span"));
      bars.appendChild(document.createElement("span"));
      statusEl.appendChild(bars);
      const sr = document.createElement("span"); sr.className = "it-sr-only"; sr.textContent = "Speaking"; statusEl.appendChild(sr);
    }
    if (options.muted) { const sr = document.createElement("span"); sr.className = "it-sr-only"; sr.textContent = "Muted"; statusEl.appendChild(sr); }
    if (options.deafened) { const sr = document.createElement("span"); sr.className = "it-sr-only"; sr.textContent = "Deafened"; statusEl.appendChild(sr); }
    if (options.trailing) {
      statusEl.appendChild(options.trailing);
    }
    el.appendChild(statusEl);
  }
  if (options.onClick) {
    el.addEventListener("click", (evt) => {
      if (el instanceof HTMLButtonElement && el.disabled) return;
      if (!options.disabled) options.onClick?.(evt as MouseEvent);
    });
  }
  attachOptionalItTooltip(el, options);
  return el;
}
"#;

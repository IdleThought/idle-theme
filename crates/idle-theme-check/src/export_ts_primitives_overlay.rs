//! Deterministic generator for `ts/primitives.ts` (part 4: popover controller and hotkey input).

pub(crate) const PRIMITIVES_TS_OVERLAY: &str = r#"export interface ItPopoverOptions {
  trigger: HTMLElement;
  content: Node | readonly Node[];
  ariaLabel?: string;
  placement?: ItTooltipPlacement;
  className?: string;
  onOpenChange?: (open: boolean) => void;
}

export interface ItPopoverHandle {
  element: HTMLDivElement;
  isOpen: () => boolean;
  open: () => void;
  close: () => void;
  toggle: () => void;
  reposition: () => void;
  destroy: () => void;
}

export interface ItHotkeyInputOptions {
  value?: string | null;
  placeholder?: string;
  recordingLabel?: string;
  ariaLabel?: string;
  clearAriaLabel?: string;
  size?: "default" | "sm";
  disabled?: boolean;
  className?: string;
  onChange?: (binding: string | null) => void;
}

export interface ItHotkeyInputHandle {
  element: HTMLDivElement;
  setValue: (value: string | null) => void;
  getValue: () => string | null;
  isRecording: () => boolean;
  setDisabled: (disabled: boolean) => void;
  destroy: () => void;
}

let popoverIdCounter = 0;

function roundViewportPct(value: number): number {
  if (!Number.isFinite(value)) return 0;
  return Math.round(Math.min(100, Math.max(0, value)) * 1000) / 1000;
}

function positionPopoverSurface(
  trigger: HTMLElement,
  surface: HTMLElement,
  placement: ItTooltipPlacement,
): void {
  const vw = window.innerWidth;
  const vh = window.innerHeight;
  if (!Number.isFinite(vw) || !Number.isFinite(vh) || vw <= 1 || vh <= 1) return;
  const gap = 6;
  const margin = 8;
  const tr = trigger.getBoundingClientRect();
  const pr = surface.getBoundingClientRect();
  const ow = Number.isFinite(pr.width) ? Math.max(0, pr.width) : 0;
  const oh = Number.isFinite(pr.height) ? Math.max(0, pr.height) : 0;
  const maxX = Math.max(margin, vw - ow - margin);
  const maxY = Math.max(margin, vh - oh - margin);

  let x = margin;
  let y = margin;
  if (placement === "left" || placement === "right") {
    const leftX = tr.left - ow - gap;
    const rightX = tr.right + gap;
    const leftFits = leftX >= margin;
    const rightFits = rightX + ow <= vw - margin;
    const chosenX =
      placement === "left"
        ? leftFits || !rightFits
          ? leftX
          : rightX
        : rightFits || !leftFits
          ? rightX
          : leftX;
    x = Math.min(maxX, Math.max(margin, chosenX));
    y = Math.min(maxY, Math.max(margin, tr.top + (tr.height - oh) * 0.5));
  } else {
    const topY = tr.top - oh - gap;
    const botY = tr.bottom + gap;
    const topFits = topY >= margin;
    const botFits = botY + oh <= vh - margin;
    let chosenY = botY;
    if (placement === "top") {
      chosenY = topFits || (!botFits && tr.top >= vh - tr.bottom) ? topY : botY;
    } else {
      chosenY = botFits || (!topFits && vh - tr.bottom >= tr.top) ? botY : topY;
    }
    x = Math.min(maxX, Math.max(margin, tr.left + (tr.width - ow) * 0.5));
    y = Math.min(maxY, Math.max(margin, chosenY));
  }

  surface.style.left = `${roundViewportPct((x / vw) * 100)}%`;
  surface.style.top = `${roundViewportPct((y / vh) * 100)}%`;
}

export function createItPopover(options: ItPopoverOptions): ItPopoverHandle {
  const { trigger } = options;
  const placement: ItTooltipPlacement = options.placement ?? "bottom";
  const surface = document.createElement("div");
  popoverIdCounter += 1;
  const surfaceId = `it-popover-${popoverIdCounter}`;
  surface.id = surfaceId;
  surface.className = "it-popover";
  surface.setAttribute("role", "dialog");
  surface.setAttribute("aria-label", options.ariaLabel ?? "Popover");
  surface.setAttribute("data-it-positioned", "true");
  surface.setAttribute("data-it-ready", "false");
  appendExtraClasses(surface, options.className);

  if (Array.isArray(options.content)) {
    for (const node of options.content) surface.appendChild(node);
  } else {
    surface.appendChild(options.content as Node);
  }

  trigger.setAttribute("aria-haspopup", "dialog");
  trigger.setAttribute("aria-controls", surfaceId);
  trigger.setAttribute("aria-expanded", "false");

  let opened = false;
  let listenersAttached = false;

  const reposition = (): void => {
    if (!opened) return;
    positionPopoverSurface(trigger, surface, placement);
  };

  const onDocumentPointerDown = (evt: PointerEvent): void => {
    if (!opened) return;
    const target = evt.target;
    if (!(target instanceof Node)) return;
    if (trigger.contains(target) || surface.contains(target)) return;
    close();
  };

  const onDocumentKeyDown = (evt: KeyboardEvent): void => {
    if (!opened || evt.key !== "Escape") return;
    evt.stopPropagation();
    const shouldRefocus = surface.contains(document.activeElement);
    close();
    if (shouldRefocus) trigger.focus();
  };

  const onViewportChange = (): void => {
    reposition();
  };

  const detachGlobal = (): void => {
    if (!listenersAttached) return;
    document.removeEventListener("pointerdown", onDocumentPointerDown, true);
    document.removeEventListener("keydown", onDocumentKeyDown, true);
    window.removeEventListener("resize", onViewportChange, true);
    window.removeEventListener("scroll", onViewportChange, true);
    listenersAttached = false;
  };

  const attachGlobal = (): void => {
    if (listenersAttached) return;
    document.addEventListener("pointerdown", onDocumentPointerDown, true);
    document.addEventListener("keydown", onDocumentKeyDown, true);
    window.addEventListener("resize", onViewportChange, true);
    window.addEventListener("scroll", onViewportChange, true);
    listenersAttached = true;
  };

  const open = (): void => {
    if (opened || !trigger.isConnected) return;
    dismissItTooltip();
    opened = true;
    surface.setAttribute("data-it-ready", "false");
    surface.style.left = "0%";
    surface.style.top = "0%";
    document.body.appendChild(surface);
    positionPopoverSurface(trigger, surface, placement);
    surface.setAttribute("data-it-ready", "true");
    trigger.setAttribute("aria-expanded", "true");
    attachGlobal();
    options.onOpenChange?.(true);
  };

  const close = (): void => {
    if (!opened) return;
    opened = false;
    surface.remove();
    trigger.setAttribute("aria-expanded", "false");
    detachGlobal();
    options.onOpenChange?.(false);
  };

  const toggle = (): void => {
    if (opened) {
      close();
    } else {
      open();
    }
  };

  const onTriggerClick = (): void => {
    toggle();
  };
  trigger.addEventListener("click", onTriggerClick);

  return {
    element: surface,
    isOpen: (): boolean => opened,
    open,
    close,
    toggle,
    reposition,
    destroy: (): void => {
      trigger.removeEventListener("click", onTriggerClick);
      close();
      trigger.removeAttribute("aria-expanded");
      trigger.removeAttribute("aria-controls");
      trigger.removeAttribute("aria-haspopup");
    },
  };
}

export function formatHotkeyEvent(evt: KeyboardEvent): string | null {
  const key = evt.key;
  if (
    key === "Escape" ||
    key === "Control" ||
    key === "Alt" ||
    key === "Shift" ||
    key === "Meta"
  ) {
    return null;
  }
  let base = "";
  if (evt.code.startsWith("Key") && evt.code.length === 4) {
    base = evt.code.slice(3).toUpperCase();
  } else if (evt.code.startsWith("Digit") && evt.code.length === 6) {
    base = evt.code.slice(5);
  } else if (evt.code.startsWith("Numpad") && evt.code.length > 6) {
    base = evt.code;
  } else if (key === " ") {
    base = "Space";
  } else if (key.length === 1) {
    base = key.toUpperCase();
  } else if (key) {
    base = key;
  }
  if (!base) return null;

  const parts: string[] = [];
  if (evt.ctrlKey) parts.push("Ctrl");
  if (evt.altKey) parts.push("Alt");
  if (evt.shiftKey) parts.push("Shift");
  if (evt.metaKey) parts.push("Meta");
  parts.push(base);
  return parts.join("+");
}

export function createItHotkeyInput(options: ItHotkeyInputOptions = {}): ItHotkeyInputHandle {
  const placeholder = options.placeholder ?? "Not set";
  const recordingLabel = options.recordingLabel ?? "Press a key...";
  const ariaLabel = options.ariaLabel ?? "Keyboard shortcut";
  const clearAriaLabel = options.clearAriaLabel ?? "Clear shortcut";
  const size = options.size ?? "default";

  let currentValue: string | null = options.value?.trim() || null;
  let recording = false;
  let disabled = Boolean(options.disabled);

  const root = document.createElement("div");
  root.className = "it-hotkey-input";
  root.setAttribute("role", "group");
  root.setAttribute("aria-label", ariaLabel);
  if (size === "sm") root.classList.add("is-sm");
  appendExtraClasses(root, options.className);

  const trigger = document.createElement("button");
  trigger.type = "button";
  trigger.className = "it-hotkey-trigger";
  trigger.setAttribute("aria-pressed", "false");

  const valueEl = document.createElement("span");
  valueEl.className = "it-hotkey-value";
  trigger.appendChild(valueEl);

  const clearBtn = createItIconButton({
    icon: "close",
    ariaLabel: clearAriaLabel,
    size: "sm",
    variant: "ghost",
    className: "it-hotkey-clear",
    onClick: () => {
      if (disabled || !currentValue) return;
      dismissItTooltip();
      currentValue = null;
      recording = false;
      sync();
      options.onChange?.(null);
    },
  });

  root.appendChild(trigger);
  root.appendChild(clearBtn);

  const sync = (): void => {
    root.classList.toggle("is-recording", recording && !disabled);
    root.classList.toggle("is-disabled", disabled);
    trigger.disabled = disabled;
    trigger.setAttribute("aria-pressed", recording && !disabled ? "true" : "false");
    if (disabled) {
      trigger.setAttribute("aria-disabled", "true");
    } else {
      trigger.removeAttribute("aria-disabled");
    }
    trigger.setAttribute("aria-label", currentValue ? `${ariaLabel}: ${currentValue}` : ariaLabel);

    if (recording && !disabled) {
      valueEl.textContent = recordingLabel;
      valueEl.classList.remove("is-placeholder");
    } else if (currentValue) {
      valueEl.textContent = currentValue;
      valueEl.classList.remove("is-placeholder");
    } else {
      valueEl.textContent = placeholder;
      valueEl.classList.add("is-placeholder");
    }
    clearBtn.hidden = !currentValue || recording || disabled;
    clearBtn.disabled = disabled;
  };

  const onTriggerClick = (): void => {
    if (disabled) return;
    recording = !recording;
    sync();
  };
  const onTriggerBlur = (): void => {
    if (recording) {
      recording = false;
      sync();
    }
  };
  const onTriggerKeyDown = (evt: KeyboardEvent): void => {
    if (!recording || disabled) return;
    if (evt.key === "Escape") {
      evt.preventDefault();
      evt.stopPropagation();
      recording = false;
      sync();
      return;
    }
    const combo = formatHotkeyEvent(evt);
    if (combo) {
      evt.preventDefault();
      evt.stopPropagation();
      currentValue = combo;
      recording = false;
      sync();
      options.onChange?.(combo);
    }
  };

  trigger.addEventListener("click", onTriggerClick);
  trigger.addEventListener("blur", onTriggerBlur);
  trigger.addEventListener("keydown", onTriggerKeyDown);
  sync();

  return {
    element: root,
    setValue: (next: string | null): void => {
      currentValue = next?.trim() || null;
      recording = false;
      sync();
    },
    getValue: (): string | null => currentValue,
    isRecording: (): boolean => recording,
    setDisabled: (next: boolean): void => {
      disabled = next;
      if (disabled) recording = false;
      sync();
    },
    destroy: (): void => {
      trigger.removeEventListener("click", onTriggerClick);
      trigger.removeEventListener("blur", onTriggerBlur);
      trigger.removeEventListener("keydown", onTriggerKeyDown);
    },
  };
}
"#;

//! Deterministic generator for `ts/primitives.ts` (part 5: hotkey input).

pub(crate) const PRIMITIVES_TS_HOTKEY: &str = r#"export interface ItHotkeyInputOptions extends ItTooltipAttachProps {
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

export function formatHotkeyEvent(evt: KeyboardEvent): string | null {
  const key = evt.key;
  if (
    evt.repeat ||
    evt.isComposing ||
    key === "Escape" ||
    key === "Control" ||
    key === "Alt" ||
    key === "Shift" ||
    key === "Meta" ||
    key === "Dead" ||
    key === "CapsLock" ||
    key === "NumLock" ||
    key === "ScrollLock"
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

function splitHotkeyParts(combo: string): string[] {
  const parts: string[] = [];
  let start = 0;
  for (let i = 0; i < combo.length; i++) {
    if (combo[i] === "+") {
      if (i > start) {
        parts.push(combo.slice(start, i));
        start = i + 1;
      } else if (i + 1 === combo.length) {
        parts.push("+");
        start = combo.length;
      }
    }
  }
  if (start < combo.length) {
    parts.push(combo.slice(start));
  }
  return parts;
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
      trigger.focus();
      options.onChange?.(null);
    },
  });
  const liveStatus = document.createElement("span");
  liveStatus.className = "it-sr-only";
  liveStatus.setAttribute("role", "status");
  liveStatus.setAttribute("aria-live", "polite");

  root.appendChild(trigger);
  root.appendChild(clearBtn);
  root.appendChild(liveStatus);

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
    trigger.setAttribute(
      "aria-label",
      recording && !disabled
        ? `${ariaLabel}: ${recordingLabel}`
        : currentValue
          ? `${ariaLabel}: ${currentValue}`
          : ariaLabel,
    );

    if (recording && !disabled) {
      valueEl.textContent = recordingLabel;
      valueEl.classList.remove("is-placeholder");
    } else if (currentValue) {
      valueEl.textContent = "";
      for (const part of splitHotkeyParts(currentValue)) {
        const cap = document.createElement("kbd");
        cap.className = "it-hotkey-key";
        cap.textContent = part;
        valueEl.appendChild(cap);
      }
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
    if (evt.key === "Tab" && !evt.ctrlKey && !evt.altKey && !evt.metaKey) {
      recording = false;
      liveStatus.textContent = "Recording cancelled";
      sync();
      return;
    }
    if (evt.key === "Escape") {
      evt.preventDefault();
      evt.stopPropagation();
      recording = false;
      liveStatus.textContent = "Recording cancelled";
      sync();
      return;
    }
    const combo = formatHotkeyEvent(evt);
    if (combo) {
      evt.preventDefault();
      evt.stopPropagation();
      currentValue = combo;
      recording = false;
      liveStatus.textContent = `Shortcut set to ${combo}`;
      sync();
      options.onChange?.(combo);
    }
  };

  trigger.addEventListener("click", onTriggerClick);
  trigger.addEventListener("blur", onTriggerBlur);
  trigger.addEventListener("keydown", onTriggerKeyDown);
  const disposeTooltip = attachOptionalItTooltip(root, options);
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
      disposeTooltip?.();
      disposeItTooltip(clearBtn);
      trigger.removeEventListener("click", onTriggerClick);
      trigger.removeEventListener("blur", onTriggerBlur);
      trigger.removeEventListener("keydown", onTriggerKeyDown);
    },
  };
}
"#;

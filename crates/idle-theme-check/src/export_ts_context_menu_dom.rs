//! Deterministic generator for `ts/context_menu.ts` (part 2: DOM builders and public API).

pub(crate) const CONTEXT_MENU_TS_API: &str = r#"function buildHeaderNode(entry: ItContextMenuHeaderEntry): HTMLDivElement {
  const sec = document.createElement("div");
  sec.className = entry.uppercase
    ? "it-context-menu-section is-uppercase"
    : "it-context-menu-section";
  sec.setAttribute("role", "presentation");

  const heading = document.createElement("span");
  heading.className = "it-context-menu-section-title";
  heading.textContent = entry.title;
  sec.appendChild(heading);

  if (entry.subtitle) {
    const sub = document.createElement("span");
    sub.className = "it-context-menu-section-sub";
    sub.textContent = entry.subtitle;
    sec.appendChild(sub);
  }
  return sec;
}

function buildActionButton(
  entry: ItContextMenuActionEntry | ItContextMenuToggleEntry,
  isToggle: boolean,
): HTMLButtonElement {
  const btn = document.createElement("button");
  btn.type = "button";
  btn.className = "it-menu-item";
  btn.tabIndex = -1;
  btn.setAttribute("role", isToggle ? "menuitemcheckbox" : "menuitem");
  if (!isToggle && entry.kind === "action" && entry.tone && entry.tone !== "neutral") {
    btn.classList.add(`is-${entry.tone}`);
  }
  if (entry.disabled) {
    btn.disabled = true;
    btn.setAttribute("aria-disabled", "true");
  }
  if (entry.icon) {
    btn.appendChild(createItIcon(entry.icon, "xs"));
  }
  const labelEl = document.createElement("span");
  labelEl.className = "it-menu-item-label";
  labelEl.textContent = entry.label;
  btn.appendChild(labelEl);

  if (isToggle && entry.kind === "toggle") {
    btn.setAttribute("aria-checked", entry.checked ? "true" : "false");
    const checkSlot = document.createElement("span");
    checkSlot.className = "it-menu-item-check";
    checkSlot.setAttribute("aria-hidden", "true");
    if (entry.checked) {
      checkSlot.appendChild(createItIcon("check", "xs"));
    }
    btn.appendChild(checkSlot);
  }
  return btn;
}

export function openItContextMenu(
  clientX: number,
  clientY: number,
  entries: readonly ItContextMenuEntry[],
  options: ItContextMenuOptions = {},
): ItContextMenuHandle {
  dismissItTooltip();
  dismissItContextMenu();

  const layer = ensureItOverlayLayer();
  const menu = document.createElement("div");
  menu.className = "it-context-menu";
  menu.setAttribute("role", "menu");
  menu.setAttribute("aria-label", options.ariaLabel ?? "Context menu");
  menu.setAttribute("data-it-ready", "false");
  menu.tabIndex = -1;
  appendClasses(menu, options.className);
  menu.addEventListener("contextmenu", (evt) => {
    evt.preventDefault();
    evt.stopPropagation();
  });

  const sliderHandles: ItSliderHandle[] = [];
  const enabledItems: HTMLButtonElement[] = [];
  for (const entry of entries) {
    if (entry.kind === "header") {
      menu.appendChild(buildHeaderNode(entry));
    } else if (entry.kind === "divider") {
      const sep = document.createElement("div");
      sep.className = "it-context-menu-divider";
      sep.setAttribute("role", "separator");
      menu.appendChild(sep);
    } else if (entry.kind === "slider") {
      const row = document.createElement("div");
      row.className = "it-context-menu-control";
      row.setAttribute("role", "none");
      const handle = createItSlider({
        label: entry.label,
        min: entry.min,
        max: entry.max,
        step: entry.step,
        value: entry.value,
        detents: entry.detents,
        snapEpsilonPct: entry.snapEpsilonPct,
        formatValue: entry.formatValue,
        disabled: entry.disabled,
        onInput: entry.onInput,
        onChange: entry.onChange,
      });
      sliderHandles.push(handle);
      row.appendChild(handle.element);
      menu.appendChild(row);
    } else if (entry.kind === "toggle") {
      const btn = buildActionButton(entry, true);
      if (!entry.disabled) enabledItems.push(btn);
      btn.addEventListener("click", () => {
        if (entry.disabled) return;
        const nextChecked = !entry.checked;
        dismissItContextMenu();
        entry.onToggle(nextChecked);
      });
      menu.appendChild(btn);
    } else if (entry.kind === "action") {
      const btn = buildActionButton(entry, false);
      if (!entry.disabled) enabledItems.push(btn);
      btn.addEventListener("click", () => {
        if (entry.disabled) return;
        dismissItContextMenu();
        entry.onSelect();
      });
      menu.appendChild(btn);
    }
  }

  const anchorNode: Element | null =
    options.anchor ??
    (typeof document.elementFromPoint === "function"
      ? document.elementFromPoint(clientX, clientY)
      : null);

  const reposition = (): void => {
    if (!menu.isConnected) return;
    const layerRect = layer.getBoundingClientRect();
    const boundsRect = resolveItOverlayBoundsRect(layerRect, anchorNode, options.bounds);
    const avoidRects = collectItOverlayAvoidRects(layerRect, anchorNode, options.avoid);
    applyItOverlayBoundsVars(menu, boundsRect, layerRect);
    const pos = computeItPointOverlayPosition(
      clientX,
      clientY,
      menu.getBoundingClientRect(),
      layerRect,
      boundsRect,
      avoidRects,
    );
    if (!pos) return;
    const left = `${pos.leftPct}%`;
    const top = `${pos.topPct}%`;
    if (menu.style.left !== left) menu.style.left = left;
    if (menu.style.top !== top) menu.style.top = top;
  };

  menu.style.left = "0%";
  menu.style.top = "0%";
  layer.appendChild(menu);
  reposition();
  menu.setAttribute("data-it-ready", "true");

  const scheduleReposition = (): void => {
    if (!activeMenu || activeMenu.menu !== menu || activeMenu.rafId !== 0) return;
    const run = (): void => {
      if (!activeMenu || activeMenu.menu !== menu) return;
      activeMenu.rafId = 0;
      reposition();
    };
    if (typeof requestAnimationFrame === "function") activeMenu.rafId = requestAnimationFrame(run);
    else run();
  };

  let resizeObserver: ResizeObserver | null = null;
  if (typeof ResizeObserver === "function") {
    resizeObserver = new ResizeObserver(scheduleReposition);
    resizeObserver.observe(menu);
    const boundsEl = resolveItOverlayBoundsElement(anchorNode, options.bounds);
    if (boundsEl) resizeObserver.observe(boundsEl);
  }

  const restoreFocus = document.activeElement instanceof HTMLElement ? document.activeElement : null;
  activeMenu = { menu, restoreFocus, enabledItems, sliderHandles, resizeObserver, rafId: 0, onClose: options.onClose };
  lastViewportW = typeof window !== "undefined" ? window.innerWidth : 0;
  bindGlobal();
  const firstEnabled = enabledItems[0];
  if (firstEnabled) firstEnabled.focus();
  else menu.focus();

  return {
    element: menu,
    close: () => {
      if (activeMenu && activeMenu.menu === menu) {
        dismissItContextMenu();
      }
    },
  };
}

export function attachItContextMenu(
  target: HTMLElement,
  buildItems: () => readonly ItContextMenuEntry[],
  options: ItContextMenuOptions = {},
): () => void {
  const existing = attachedMenuDisposers.get(target);
  if (existing) existing();
  let currentHandle: ItContextMenuHandle | null = null;
  const openAt = (x: number, y: number): void => {
    const items = buildItems();
    if (items.length === 0) return;
    currentHandle = openItContextMenu(x, y, items, {
      ...options,
      anchor: options.anchor ?? target,
      onClose: () => {
        currentHandle = null;
        options.onClose?.();
      },
    });
  };
  const onContextMenu = (evt: MouseEvent): void => {
    evt.preventDefault();
    evt.stopPropagation();
    openAt(evt.clientX, evt.clientY);
  };
  const onKeyDown = (evt: KeyboardEvent): void => {
    if (evt.key === "ContextMenu" || (evt.shiftKey && evt.key === "F10")) {
      evt.preventDefault();
      evt.stopPropagation();
      const r = target.getBoundingClientRect();
      openAt(r.left + Math.min(r.width * 0.5, 24), r.bottom);
    }
  };
  target.addEventListener("contextmenu", onContextMenu);
  target.addEventListener("keydown", onKeyDown);
  const dispose = (): void => {
    target.removeEventListener("contextmenu", onContextMenu);
    target.removeEventListener("keydown", onKeyDown);
    if (attachedMenuDisposers.get(target) === dispose) {
      attachedMenuDisposers.delete(target);
    }
    currentHandle?.close();
    currentHandle = null;
  };
  attachedMenuDisposers.set(target, dispose);
  return dispose;
}
"#;

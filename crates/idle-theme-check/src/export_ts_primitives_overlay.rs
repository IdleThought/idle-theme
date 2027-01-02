//! Deterministic generator for `ts/primitives.ts` (part 4: bounded popover controller).

pub(crate) const PRIMITIVES_TS_OVERLAY: &str = r#"export interface ItPopoverOptions {
  trigger: HTMLElement;
  content: Node | readonly Node[];
  ariaLabel?: string;
  placement?: ItTooltipPlacement;
  bounds?: ItOverlayBoundsSource;
  avoid?: readonly ItOverlayBoundsSource[];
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

let popoverIdCounter = 0;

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
  let resizeObserver: ResizeObserver | null = null;

  const detachResizeObserver = (): void => {
    if (resizeObserver) {
      resizeObserver.disconnect();
      resizeObserver = null;
    }
  };

  const reposition = (): void => {
    if (!opened) return;
    if (!trigger.isConnected) {
      close();
      return;
    }
    const layer = ensureItOverlayLayer();
    if (!surface.parentNode) {
      layer.appendChild(surface);
    }
    const layerRect = layer.getBoundingClientRect();
    const triggerRect = trigger.getBoundingClientRect();
    const boundsRect = resolveItOverlayBoundsRect(layerRect, trigger, options.bounds);
    const avoidRects = collectItOverlayAvoidRects(layerRect, trigger, options.avoid);
    applyItOverlayBoundsVars(surface, boundsRect, layerRect);
    const pos = computeItAnchoredOverlayPosition(
      triggerRect,
      surface.getBoundingClientRect(),
      layerRect,
      boundsRect,
      avoidRects,
      placement,
      true,
    );
    if (!pos) return;
    const left = `${pos.leftPct}%`;
    const top = `${pos.topPct}%`;
    if (surface.style.left !== left) surface.style.left = left;
    if (surface.style.top !== top) surface.style.top = top;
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
    if (document.querySelector(".it-context-menu")) return;
    evt.stopPropagation();
    const shouldRefocus = surface.contains(document.activeElement);
    close();
    if (shouldRefocus) trigger.focus();
  };

  let rafId = 0;
  const onViewportChange = (): void => {
    if (rafId !== 0) return;
    const run = (): void => { rafId = 0; reposition(); };
    if (typeof requestAnimationFrame === "function") rafId = requestAnimationFrame(run);
    else run();
  };

  const detachGlobal = (): void => {
    if (rafId !== 0 && typeof cancelAnimationFrame === "function") {
      cancelAnimationFrame(rafId);
    }
    rafId = 0;
    detachResizeObserver();
    if (!listenersAttached) return;
    document.removeEventListener("pointerdown", onDocumentPointerDown, true);
    document.removeEventListener("keydown", onDocumentKeyDown, true);
    window.removeEventListener("resize", onViewportChange, true);
    window.removeEventListener("scroll", onViewportChange, true);
    listenersAttached = false;
  };

  const attachGlobal = (): void => {
    if (!listenersAttached) {
      document.addEventListener("pointerdown", onDocumentPointerDown, true);
      document.addEventListener("keydown", onDocumentKeyDown, true);
      window.addEventListener("resize", onViewportChange, { capture: true, passive: true });
      window.addEventListener("scroll", onViewportChange, { capture: true, passive: true });
      listenersAttached = true;
    }
    detachResizeObserver();
    if (typeof ResizeObserver === "function") {
      resizeObserver = new ResizeObserver(onViewportChange);
      resizeObserver.observe(surface);
      resizeObserver.observe(trigger);
      const boundsEl = resolveItOverlayBoundsElement(trigger, options.bounds);
      if (boundsEl) resizeObserver.observe(boundsEl);
    }
  };

  const open = (): void => {
    if (opened || !trigger.isConnected) return;
    dismissItTooltip();
    opened = true;
    const layer = ensureItOverlayLayer();
    surface.setAttribute("data-it-ready", "false");
    surface.style.left = "0%";
    surface.style.top = "0%";
    layer.appendChild(surface);
    reposition();
    if (!opened) return;
    surface.setAttribute("data-it-ready", "true");
    surface.tabIndex = -1;
    trigger.setAttribute("aria-expanded", "true");
    attachGlobal();
    surface.focus();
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
      detachResizeObserver();
      trigger.removeAttribute("aria-expanded");
      trigger.removeAttribute("aria-controls");
      trigger.removeAttribute("aria-haspopup");
    },
  };
}
"#;

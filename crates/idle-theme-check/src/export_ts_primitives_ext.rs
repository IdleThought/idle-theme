//! Deterministic generator for `ts/primitives.ts` (part 2: tile, rows, header, confirm).

pub(crate) const PRIMITIVES_TS_LAYOUT: &str = r#"export function createItTile(options: ItTileOptions): HTMLDivElement {
  const tile = document.createElement("div");
  tile.className = "it-tile";
  const tone: ItTileTone = options.tone ?? "default";
  if (tone !== "default") tile.classList.add(`is-${tone}`);
  const clickable = Boolean(options.onClick);
  const interactive = Boolean(options.interactive || clickable);
  if (clickable) {
    tile.classList.add("is-interactive");
    tile.tabIndex = 0;
  } else if (interactive) {
    tile.classList.add("is-interactive");
  }
  if (options.selected) tile.classList.add("is-selected");
  if (clickable) {
    tile.setAttribute("role", "button");
    if (options.selected !== undefined) tile.setAttribute("aria-pressed", options.selected ? "true" : "false");
    tile.addEventListener("click", (evt) => options.onClick?.(evt));
    tile.addEventListener("keydown", (evt) => {
      if (evt.target !== tile || evt.repeat) return;
      if (evt.key === "Enter") { evt.preventDefault(); tile.click(); }
      else if (evt.key === " ") evt.preventDefault();
    });
    tile.addEventListener("keyup", (evt) => {
      if (evt.target === tile && evt.key === " ") tile.click();
    });
  }
  appendExtraClasses(tile, options.className);

  if (options.header) tile.appendChild(options.header);
  const body = document.createElement("div");
  body.className = "it-tile-body";
  if (options.body) {
    if (Array.isArray(options.body)) {
      for (const node of options.body) body.appendChild(node);
    } else {
      body.appendChild(options.body as Node);
    }
  }
  tile.appendChild(body);
  if (options.footer) {
    const foot = document.createElement("div");
    foot.className = "it-tile-foot";
    foot.appendChild(options.footer);
    tile.appendChild(foot);
  }
  attachOptionalItTooltip(tile, options);
  return tile;
}

export function createItSettingRow(options: ItSettingRowOptions): HTMLDivElement {
  const row = document.createElement("div");
  row.className = "it-setting-row";
  if (options.disabled) {
    row.classList.add("is-disabled");
  }
  appendExtraClasses(row, options.className);

  const copy = document.createElement("div");
  copy.className = "it-setting-row-copy";
  const titleWrap = document.createElement("div");
  titleWrap.className = "it-setting-row-title";
  const ctrlEl = options.control instanceof HTMLElement ? options.control : null;
  const labelEl = document.createElement(ctrlEl?.id ? "label" : "span");
  if (labelEl instanceof HTMLLabelElement && ctrlEl?.id) labelEl.htmlFor = ctrlEl.id;
  labelEl.className = "it-setting-row-label";
  labelEl.textContent = options.label;
  titleWrap.appendChild(labelEl);
  copy.appendChild(titleWrap);

  if (options.description) {
    const desc = document.createElement("p");
    desc.className = "it-setting-row-desc";
    desc.textContent = options.description;
    if (ctrlEl?.id) {
      desc.id = `${ctrlEl.id}-desc`;
      ctrlEl.setAttribute("aria-describedby", desc.id);
    }
    copy.appendChild(desc);
  }

  const controlWrap = document.createElement("div");
  controlWrap.className = "it-setting-row-control";
  controlWrap.appendChild(options.control);

  row.appendChild(copy);
  row.appendChild(controlWrap);
  attachOptionalItTooltip(row, options);
  return row;
}

export function createItPageHeader(options: ItPageHeaderOptions): HTMLElement {
  const header = document.createElement("header");
  header.className = options.compact ? "it-page-header is-compact" : "it-page-header";
  appendExtraClasses(header, options.className);

  const main = document.createElement("div");
  main.className = "it-page-header-main";
  if (options.leading) {
    const lead = document.createElement("div");
    lead.className = "it-page-header-leading";
    lead.appendChild(options.leading);
    main.appendChild(lead);
  }

  const copy = document.createElement("div");
  copy.className = "it-page-header-copy";
  if (options.eyebrow) {
    const eyebrowEl = document.createElement("span");
    eyebrowEl.className = "it-page-eyebrow";
    eyebrowEl.textContent = options.eyebrow;
    copy.appendChild(eyebrowEl);
  }
  const headingRow = document.createElement("div");
  headingRow.className = "it-page-title-row";
  const level = Math.min(6, Math.max(1, Math.round(options.headingLevel ?? 1)));
  const heading = document.createElement(`h${level}`);
  heading.className = "it-page-title";
  heading.textContent = options.title;
  headingRow.appendChild(heading);
  if (options.badge) headingRow.appendChild(options.badge);
  copy.appendChild(headingRow);

  if (options.subtitle) {
    const sub = document.createElement("p");
    sub.className = "it-page-subtitle";
    sub.textContent = options.subtitle;
    copy.appendChild(sub);
  }
  main.appendChild(copy);
  header.appendChild(main);

  if (options.actions) {
    const actionsWrap = document.createElement("div");
    actionsWrap.className = "it-page-actions";
    actionsWrap.appendChild(options.actions);
    header.appendChild(actionsWrap);
  }
  return header;
}

export function createItInlineConfirm(options: ItInlineConfirmOptions): ItInlineConfirmHandle {
  const root = document.createElement("div");
  root.setAttribute("role", "group");
  root.setAttribute("aria-label", options.label);

  const disabled = Boolean(options.disabled);
  const variant: ItButtonVariant = options.variant ?? "danger";
  const size = options.size ?? "sm";
  const confirmLabel = options.confirmLabel ?? "Confirm";
  const cancelLabel = options.cancelLabel ?? "Cancel";
  const promptText = options.label.trimEnd().endsWith("?") ? options.label : `${options.label}?`;
  let armed = Boolean(options.armed && !disabled);

  const disposeChildTooltips = (): void => {
    for (const child of Array.from(root.querySelectorAll<HTMLElement>("button"))) {
      disposeItTooltip(child);
    }
  };
  const render = (): void => {
    disposeChildTooltips();
    root.className = "it-inline-confirm";
    if (armed) root.classList.add("is-armed");
    if (disabled) root.classList.add("is-disabled");
    appendExtraClasses(root, options.className);

    if (armed) {
      const prompt = document.createElement("span");
      prompt.className = "it-inline-confirm-prompt";
      prompt.setAttribute("role", "status");
      prompt.setAttribute("aria-live", "polite");
      prompt.textContent = promptText;

      const actions = document.createElement("div");
      actions.className = "it-inline-confirm-actions";
      actions.appendChild(
        createItButton({
          label: confirmLabel,
          variant,
          size,
          disabled,
          onClick: () => {
            if (!disabled && armed) {
              armed = false;
              render();
              options.onConfirm?.();
            }
          },
        }),
      );
      const cancelBtn = createItButton({
        label: cancelLabel,
        variant: "ghost",
        size,
        onClick: () => {
          if (armed) {
            armed = false;
            render();
            root.querySelector<HTMLButtonElement>("button")?.focus();
          }
        },
      });
      actions.appendChild(cancelBtn);
      root.replaceChildren(prompt, actions);
      cancelBtn.focus();
    } else {
      root.replaceChildren(
        createItButton({
          label: options.label,
          variant,
          size,
          disabled,
          onClick: () => {
            if (!disabled && !armed) {
              armed = true;
              render();
            }
          },
        }),
      );
    }
  };

  const onKeyDown = (evt: KeyboardEvent): void => {
    if (evt.key === "Escape" && armed) {
      evt.stopPropagation();
      armed = false;
      render();
      root.querySelector<HTMLButtonElement>("button")?.focus();
    }
  };
  root.addEventListener("keydown", onKeyDown);
  const disposeTooltip = attachOptionalItTooltip(root, options);
  render();

  return {
    element: root,
    setArmed: (nextArmed: boolean): void => {
      const target = nextArmed && !disabled;
      if (target === armed) return;
      armed = target;
      render();
    },
    isArmed: (): boolean => armed,
    destroy: (): void => {
      root.removeEventListener("keydown", onKeyDown);
      disposeChildTooltips();
      disposeTooltip?.();
    },
  };
}

export function createItSwitch(opts: { label: string; checked?: boolean; disabled?: boolean; description?: string; onToggle?: (checked: boolean) => void }): HTMLButtonElement {
  const btn = document.createElement("button");
  btn.type = "button"; btn.className = "it-switch"; btn.setAttribute("role", "switch");
  let checked = Boolean(opts.checked);
  const sync = (): void => { btn.classList.toggle("is-checked", checked); btn.setAttribute("aria-checked", checked ? "true" : "false"); };
  if (opts.disabled) { btn.disabled = true; btn.setAttribute("aria-disabled", "true"); }
  const track = document.createElement("span"); track.className = "it-switch-track";
  const thumb = document.createElement("span"); thumb.className = "it-switch-thumb"; track.appendChild(thumb);
  const textWrap = document.createElement("span");
  const lbl = document.createElement("span"); lbl.className = "it-switch-label"; lbl.textContent = opts.label; textWrap.appendChild(lbl);
  if (opts.description) { const d = document.createElement("span"); d.className = "it-switch-desc"; d.textContent = opts.description; textWrap.appendChild(d); }
  btn.append(track, textWrap); sync();
  btn.addEventListener("click", () => { if (btn.disabled) return; checked = !checked; sync(); opts.onToggle?.(checked); });
  return btn;
}

export function createItCheckbox(opts: { label: string; checked?: boolean; indeterminate?: boolean; disabled?: boolean; onChange?: (checked: boolean) => void }): HTMLLabelElement {
  const wrap = document.createElement("label"); wrap.className = opts.disabled ? "it-checkbox is-disabled" : "it-checkbox";
  const input = document.createElement("input"); input.type = "checkbox"; input.className = "it-checkbox-input";
  input.checked = Boolean(opts.checked); input.indeterminate = Boolean(opts.indeterminate); input.disabled = Boolean(opts.disabled);
  input.setAttribute("aria-checked", input.indeterminate ? "mixed" : input.checked ? "true" : "false");
  const box = document.createElement("span"); box.className = "it-checkbox-box"; box.setAttribute("aria-hidden", "true");
  const syncIcon = (): void => {
    input.setAttribute("aria-checked", input.indeterminate ? "mixed" : input.checked ? "true" : "false");
    box.replaceChildren();
    if (input.indeterminate) box.appendChild(createItIcon("minus", "xs"));
    else if (input.checked) box.appendChild(createItIcon("check", "xs"));
  };
  const lbl = document.createElement("span"); lbl.textContent = opts.label;
  wrap.append(input, box, lbl); syncIcon();
  input.addEventListener("change", () => { input.indeterminate = false; syncIcon(); opts.onChange?.(input.checked); });
  return wrap;
}

export function createItSpinner(size: "sm" | "md" | "lg" = "md", ariaLabel = "Loading"): HTMLSpanElement {
  const sp = document.createElement("span"); sp.className = `it-spinner is-${size}`;
  sp.setAttribute("role", "status"); sp.setAttribute("aria-label", ariaLabel); return sp;
}

export function createItBanner(opts: { tone?: "info" | "safe" | "warn" | "danger"; heading?: string; body: string; live?: boolean }): HTMLDivElement {
  const tone = opts.tone ?? "info";
  const el = document.createElement("div"); el.className = `it-banner is-${tone}`;
  if (opts.live) { el.setAttribute("role", tone === "danger" ? "alert" : "status"); el.setAttribute("aria-live", tone === "danger" ? "assertive" : "polite"); }
  else { el.setAttribute("role", "region"); el.setAttribute("aria-label", opts.heading ?? "Notice"); }
  const iconId: IconId = tone === "safe" ? "check" : tone === "warn" ? "alert-triangle" : tone === "danger" ? "alert-circle" : "info";
  const body = document.createElement("div"); body.className = "it-banner-body";
  if (opts.heading) { const st = document.createElement("strong"); st.textContent = opts.heading; body.appendChild(st); }
  body.appendChild(document.createTextNode(opts.body));
  el.append(createItIcon(iconId, "sm"), body); return el;
}

export function createItToast(opts: { tone?: "info" | "safe" | "warn" | "danger"; heading: string; body?: string; onDismiss?: () => void }): HTMLDivElement {
  const tone = opts.tone ?? "info";
  const el = document.createElement("div"); el.className = `it-toast is-${tone}`;
  const content = document.createElement("div"); content.className = "it-toast-content";
  const live = document.createElement("div"); live.setAttribute("role", tone === "danger" ? "alert" : "status"); live.setAttribute("aria-live", tone === "danger" ? "assertive" : "polite");
  const titleEl = document.createElement("p"); titleEl.className = "it-toast-title"; titleEl.textContent = opts.heading; live.appendChild(titleEl);
  if (opts.body) { const b = document.createElement("p"); b.className = "it-toast-body"; b.textContent = opts.body; live.appendChild(b); }
  content.appendChild(live); el.appendChild(content);
  if (opts.onDismiss) el.appendChild(createItIconButton({ icon: "close", ariaLabel: "Dismiss notification", size: "sm", variant: "ghost", onClick: opts.onDismiss }));
  return el;
}
"#;

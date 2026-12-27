//! Deterministic generator for `ts/primitives.ts` (part 2: tile, rows, header, confirm).

pub(crate) const PRIMITIVES_TS_LAYOUT: &str = r#"export function createItTile(options: ItTileOptions): HTMLDivElement {
  const tile = document.createElement("div");
  tile.className = "it-tile";
  const tone: ItTileTone = options.tone ?? "default";
  if (tone !== "default") tile.classList.add(`is-${tone}`);
  const clickable = Boolean(options.onClick);
  const interactive = Boolean(options.interactive || clickable);
  if (interactive) {
    tile.classList.add("is-interactive");
    tile.tabIndex = 0;
  }
  if (options.selected) tile.classList.add("is-selected");
  if (clickable) {
    tile.setAttribute("role", "button");
    tile.setAttribute("aria-pressed", options.selected ? "true" : "false");
    tile.addEventListener("click", (evt) => options.onClick?.(evt));
    tile.addEventListener("keydown", (evt) => {
      if (evt.key === "Enter" || evt.key === " ") {
        evt.preventDefault();
        tile.click();
      }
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
    row.setAttribute("aria-disabled", "true");
  }
  appendExtraClasses(row, options.className);

  const copy = document.createElement("div");
  copy.className = "it-setting-row-copy";
  const titleWrap = document.createElement("div");
  titleWrap.className = "it-setting-row-title";
  const labelEl = document.createElement("span");
  labelEl.className = "it-setting-row-label";
  labelEl.textContent = options.label;
  titleWrap.appendChild(labelEl);
  copy.appendChild(titleWrap);

  if (options.description) {
    const desc = document.createElement("p");
    desc.className = "it-setting-row-desc";
    desc.textContent = options.description;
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
  const heading = document.createElement("h1");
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
  appendExtraClasses(root, options.className);

  const disabled = Boolean(options.disabled);
  const variant: ItButtonVariant = options.variant ?? "danger";
  const size = options.size ?? "sm";
  const confirmLabel = options.confirmLabel ?? "Confirm";
  const cancelLabel = options.cancelLabel ?? "Cancel";
  const promptText = options.label.trimEnd().endsWith("?") ? options.label : `${options.label}?`;
  let armed = Boolean(options.armed && !disabled);

  const render = (): void => {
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
      actions.appendChild(
        createItButton({
          label: cancelLabel,
          variant: "ghost",
          size,
          onClick: () => {
            if (armed) {
              armed = false;
              render();
            }
          },
        }),
      );
      root.replaceChildren(prompt, actions);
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
    }
  };
  root.addEventListener("keydown", onKeyDown);
  const disposeTooltip = attachOptionalItTooltip(root, options);
  render();

  return {
    element: root,
    setArmed: (nextArmed: boolean): void => {
      armed = nextArmed && !disabled;
      render();
    },
    isArmed: (): boolean => armed,
    destroy: (): void => {
      root.removeEventListener("keydown", onKeyDown);
      disposeTooltip?.();
    },
  };
}
"#;

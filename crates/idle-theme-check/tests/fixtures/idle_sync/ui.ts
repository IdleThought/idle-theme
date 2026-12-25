export function renderSyncControls(): HTMLButtonElement {
  const btn = document.createElement("button");
  btn.style.padding = "12px";
  btn.title = "Native tooltip";
  btn.textContent = "⚙ 🔍 Settings";
  return btn;
}

export function renderCanonicalButton(): HTMLButtonElement {
  const ok = document.createElement("button");
  ok.className = "it-btn";
  ok.textContent = "Play";
  return ok;
}

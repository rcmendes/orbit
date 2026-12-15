"use strict";
// Orbit Board view (ADR 0023). The server owns every rule: each Issue in the
// snapshot carries its column, drop targets, refusal reasons, menu entries and
// confirmation copy. This page only draws them and posts what the viewer picks.

// ---------- DOM helper: text nodes only, never parsed markup (Issue text is untrusted) ----------
// The HTML parser knows the SVG namespace, so the page carries no URL literal at all.
const SVG_NS = new DOMParser().parseFromString("<svg></svg>", "text/html").querySelector("svg").namespaceURI;
function h(tag, attrs, ...kids) {
  const el = tag.startsWith("svg:") ? document.createElementNS(SVG_NS, tag.slice(4)) : document.createElement(tag);
  for (const [k, v] of Object.entries(attrs || {})) {
    if (v == null || v === false) continue;
    if (k.startsWith("on")) el.addEventListener(k.slice(2), v);
    else if (k === "style") for (const [p, val] of Object.entries(v)) el.style.setProperty(p, val);
    else el.setAttribute(k, v === true ? "" : v);
  }
  for (const kid of kids.flat(Infinity)) if (kid != null && kid !== false) el.append(kid.nodeType ? kid : String(kid));
  return el;
}
const $ = (id) => document.getElementById(id);

// ---------- token: from the fragment, else this tab's sessionStorage; only ever sent as a header ----------
const TOKEN_KEY = "orbit.token";
const NO_TOKEN = "This page has no valid token. Open the link that orbit board view printed.";
let TOKEN = (/(?:^#|&)token=([0-9a-f]{64})(?:&|$)/.exec(location.hash) || [])[1] || "";
try {
  if (TOKEN) sessionStorage.setItem(TOKEN_KEY, TOKEN);
  else TOKEN = sessionStorage.getItem(TOKEN_KEY) || "";
} catch {} // no storage: a reload shows the no-token banner
if (location.hash) history.replaceState(null, "", location.pathname + location.search);
// A 401 means the server restarted with a new token: drop ours and stop polling.
function forgetToken() {
  TOKEN = "";
  try { sessionStorage.removeItem(TOKEN_KEY); } catch {}
  S.offlineSince = Date.now();
  setBanner(NO_TOKEN);
  paintSync();
}

// ---------- constants ----------
const LAYOUTS = { columns: "Columns", queue: "Queue" };
const SORTS = { default: "Board order", priority: "Priority", key: "Issue key", created: "Created", updated: "Updated", title: "Title" };
const SORT_DIRECTIONS = {
  default: ["Priority", "Reverse priority"], priority: ["Highest first", "Lowest first"],
  key: ["1–9", "9–1"], created: ["Oldest first", "Newest first"],
  updated: ["Oldest first", "Newest first"], title: ["A–Z", "Z–A"],
};
const POLL_MS = 3000;
const QUEUE_PAGE_SIZE = 50;
const LEASE_MS = 30 * 60e3;
const CW_PRESETS = [["24h", "Last 24 hours"], ["3d", "Last 3 days"], ["1w", "Last week"], ["30d", "Last month"], ["all", "All time"]];
const CW_UNIT_MS = { h: 36e5, d: 864e5, w: 6048e5 };
const CW_KEY = "orbit.closedWindow";
const CAT_VAR = { todo: "--cat-todo", active: "--cat-active", done: "--cat-done", canceled: "--cat-canceled" };
const PRIORITIES = ["highest", "high", "medium", "low", "lowest"];

// ---------- collapsed lanes (Columns layout): {laneId: true|false} in localStorage ----------
const COLLAPSE_KEY = "orbit.collapsed";
function loadCollapsed() {
  try { const v = JSON.parse(localStorage.getItem(COLLAPSE_KEY) || "{}"); return v && typeof v === "object" ? v : {}; } catch { return {}; }
}
const isCollapsed = (id) => S.collapsed[id] ?? (id === "done");
function setCollapsed(id, v) {
  S.collapsed[id] = v;
  try { localStorage.setItem(COLLAPSE_KEY, JSON.stringify(S.collapsed)); } catch {}
}

// ---------- state ----------
const S = {
  viewer: "", wf: null, issues: [], byId: new Map(), prios: PRIORITIES, etag: null, error: "",
  sort: "default", sortOrder: "asc", boardId: "",
  layout: null, q: "", type: "", repo: "", who: "", epic: "", pulse: "", closedWin: null, teamCw: "14d",
  selected: null, showCompleted: false, collapsed: loadCollapsed(), bodies: new Map(), writing: false, writeId: null, polling: false,
  opener: null, drawerSig: "", bannerSig: "", syncedAt: null, offlineSince: null,
  decks: (() => { try { return localStorage.getItem("orbit.decks") === "1"; } catch { return false; } })(),
  queueLimit: QUEUE_PAGE_SIZE,
  collapseEmpty: (() => { try { return localStorage.getItem("orbit.collapseEmpty") === "1"; } catch { return false; } })(),
  expandedEmpty: new Set(),
  spread: new Map(), // deck top id -> viewer's choice this session; absent = closed unless a search match opens it
};
function layout() {
  if (S.layout) return S.layout;
  const q = new URLSearchParams(location.search).get("layout");
  if (Object.hasOwn(LAYOUTS, q)) return q;
  try { const saved = localStorage.getItem("orbit.layout"); if (Object.hasOwn(LAYOUTS, saved)) return saved; } catch {}
  return "columns";
}

// ---------- server calls ----------
function api(path, { body, headers } = {}) {
  const init = { cache: "no-store", headers: { "X-Orbit-Token": TOKEN, ...headers } };
  if (body !== undefined) {
    init.method = "POST";
    init.headers["Content-Type"] = "application/json";
    init.body = JSON.stringify(body);
  }
  return fetch(path, init);
}
async function refresh(flashId) {
  try {
    const r = await api("/api/snapshot", { headers: S.etag ? { "If-None-Match": S.etag } : {} });
    if (r.status === 304) { S.syncedAt = new Date(); S.offlineSince = null; setBanner(""); paintSync(); return; }
    if (!r.ok) {
      if (r.status === 401) { forgetToken(); return; }
      S.offlineSince ??= Date.now();
      setBanner(`The Board snapshot failed (HTTP ${r.status}). Retrying.`);
      paintSync();
      return;
    }
    const d = await r.json();
    S.etag = r.headers.get("ETag");
    setData(d);
    S.syncedAt = new Date(); S.offlineSince = null;
    setBanner("");
    if (!urlInitialized) { urlInitialized = true; restoreUrl(); }
    else { renderControls(); render(flashId); }
    paintSync();
  } catch {
    S.offlineSince ??= Date.now();
    setBanner("Lost the connection to orbit board view. Is the command still running?");
    paintSync();
  }
}
const hm = (d) => d.toLocaleTimeString([], { hour: "2-digit", minute: "2-digit" });
const hms = (d) => d.toLocaleTimeString([], { hour: "2-digit", minute: "2-digit", second: "2-digit" });
function paintSync() {
  $("src").textContent = S.offlineSince != null
    ? `Offline since ${hm(new Date(S.offlineSince))} — retrying`
    : S.syncedAt ? "Live" : "";
  $("src").title = S.syncedAt ? `Last synced ${hms(S.syncedAt)}` : "";
}
// One banner slot: a connection error wins, else an active-filter notice.
// Unchanged content keeps the node, so the alert is not re-announced and focus stays on its button.
function setBanner(error) {
  S.error = error;
  const node = error ? h("div", { class: "banner", role: "alert" }, error) : filterBanner();
  const sig = node ? `${error ? "error" : "filter"}|${node.textContent}` : "";
  if (sig === S.bannerSig) return;
  S.bannerSig = sig;
  $("bannerSlot").replaceChildren(...(node ? [node] : []));
}
function activeFilters() {
  return S.q !== "" || S.type !== "" || S.repo !== "" || S.who !== "" || S.epic !== "" || S.pulse !== "";
}
function clearFilters() {
  S.q = ""; S.type = ""; S.repo = ""; S.who = ""; S.epic = ""; S.pulse = "";
  viewChanged();
}
function filterBanner() {
  if (S.error || !activeFilters()) return null;
  const n = S.issues.filter((i) => !passFilters(i)).length;
  if (!n) return null;
  return h("div", { class: "banner" },
    visible().length ? `${n} ${n === 1 ? "Issue" : "Issues"} hidden by filters` : "No Issues match these filters.",
    h("button", { class: "btn", onclick: clearFilters }, "Clear filters"));
}
function setData(d) {
  S.teamCw = cwValid(d.closed_window) ? d.closed_window : "14d";
  if (d.run_folder) paintRunFolder(d.run_folder);
  S.viewer = d.viewer; S.wf = d.workflow; S.columns = d.columns || []; S.issues = d.issues || [];
  for (const i of S.issues) i.key = i.key || i.id; // Boards without a project key
  S.byId = new Map(S.issues.map((i) => [i.id, i]));
  S.boardId = d.board_id;
  S.columnPrios = d.priorities || PRIORITIES;
  S.prios = [...PRIORITIES];
  for (const i of S.issues) if (!S.prios.includes(i.priority)) S.prios.push(i.priority);
}
// The folder `orbit board view` runs in: Orbit leads the tab title, the header keeps the
// Orbit brand, with the run folder beside it and its full path in Filters.
function paintRunFolder(folder) {
  document.title = `Orbit · ${folder.name}`;
  $("runName").textContent = folder.name;
  const path = $("runPath");
  path.textContent = folder.path; path.title = folder.path;
}
// Polling pauses while the viewer is mid-gesture so a re-render never pulls the card away.
const busy = () => S.writing || document.hidden || !!menuEl || $("dlg").open || !!document.querySelector(".card.dragging");
async function poll() {
  if (!TOKEN || S.polling || busy()) return;
  S.polling = true;
  try { await refresh(); } finally { S.polling = false; }
}

// POST a write; follow CHOOSE_TRANSITION and CONFIRM_REQUIRED, then refresh.
async function send(route, i, extra, done) {
  const body = { id: i.id, version: i.updated_at, ...extra };
  S.writing = true; S.writeId = i.id;
  render();
  try {
    for (let step = 0; step < 4; step++) {
      let r, d;
      try {
        r = await api(`/api/${route}`, { body });
        d = await r.json().catch(() => ({}));
      } catch {
        toast("Lost the connection to orbit board view. Nothing was written.", true);
        return;
      }
      if (r.ok) { toast(done); await refresh(i.id); return; }
      if (r.status === 401) { forgetToken(); toast("Nothing was written: the token is no longer valid.", true); return; }
      const e = d.error || {};
      if (e.code === "CHOOSE_TRANSITION" && !body.transition) {
        const t = await chooseDlg(i, e.choices || []);
        if (!t) return;
        body.transition = t;
      } else if (e.code === "CONFIRM_REQUIRED" && !body.confirmed) {
        if (!(await confirmDlg(e.confirm))) return;
        body.confirmed = true;
      } else if (e.code === "VERSION_CONFLICT") {
        await refresh(i.id);
        toast(conflictText(i), true);
        return;
      } else {
        toast(e.detail || e.message || `The write failed (HTTP ${r.status}).`, true);
        await refresh();
        return;
      }
    }
  } finally {
    S.writing = false; S.writeId = null;
    render();
  }
}
// After a conflict the fresh snapshot is already in S; say what moved if it did.
function conflictText(i) {
  const now2 = S.byId.get(i.id), key = i.key || i.id;
  if (!now2) return `${key} changed while you were looking. Nothing was written.`;
  const delta = [];
  if (now2.status !== i.status) delta.push(`status is now ${label(now2.status)}`);
  if ((now2.assignee || "") !== (i.assignee || "")) delta.push(`assignee is now ${now2.assignee || "nobody"}`);
  const what = delta.length ? ` ${delta.join("; ")}.` : "";
  return `${key} changed while you were looking.${what} Nothing was written.`;
}
const moveToColumn = (i, colId) => send("move", i, { column: colId }, `Moved ${i.key} to ${columns().find((c) => c.id === colId)?.name || colId}`);
const moveToStatus = (i, st) => send("move", i, { status: st }, `Moved ${i.key} to ${label(st)}`);
function runStale(i, a) {
  const takeover = a.transition === "claim";
  return send(takeover ? "takeover" : "release", i, {}, takeover ? `You took over ${i.key}` : `Released ${i.key}`);
}
// Buttons that run a write go inert while one is in flight. aria-disabled (not disabled) keeps
// them focusable, so focus survives the re-render; every such onclick checks S.writing.
const writingProps = () => (S.writing ? { "aria-disabled": "true" } : {});

// ---------- workflow + issue helpers ----------
const statusDef = (name) => S.wf.statuses.find((s) => s.name === name);
const catOf = (name) => statusDef(name)?.category;
const label = (name) => (name || "").replace(/_/g, " ").replace(/^./, (c) => c.toUpperCase());
const closedCat = (c) => c === "done" || c === "canceled";
const keyOf = (ref) => S.byId.get(ref)?.key || ref;
const now = () => Date.now();
const claimState = (i) => (i.claim === "live" || i.claim === "stale" ? i.claim : null);
const needsHuman = (i) => i.needs_human || null;
const readyForHuman = (i) => !!i.ready_for_human;
const readyForAgents = (i) => !!i.ready && !i.ready_for_human;
function ago(ms) {
  const m = Math.round(Math.abs(ms) / 60e3);
  if (m < 1) return "<1 min";
  if (m < 60) return `${m} min`;
  const hr = Math.round(m / 60);
  return hr < 48 ? `${hr} h` : `${Math.round(hr / 24)} days`;
}
const clock = (iso) => new Date(iso).toLocaleTimeString([], { hour: "2-digit", minute: "2-digit" });
function timeEl(iso) {
  const d = new Date(iso);
  return h("time", { datetime: iso, title: d.toLocaleString() }, `${ago(now() - d)} ago`);
}
function ancestors(i) {
  const out = []; let p = i.parent;
  while (p && S.byId.has(p) && out.length < 8) { out.push(p); p = S.byId.get(p).parent; }
  return out;
}
// The server's plan::columns owns ids, order, names and home; only color is decided here.
const COLUMN_COLORS = { backlog: "var(--cat-todo)", pending: "var(--blocked)", ready: "var(--cat-todo)", done: "var(--cat-done)" };
const columns = () => S.columns.map((c) => ({ ...c, color: COLUMN_COLORS[c.id] || "var(--cat-active)" }));

// ---------- links: blocking edges (open or resolved), related Issues, external references ----------
const targetId = (l) => (typeof l.target === "string" ? l.target : null);
const extRef = (l) => (l.target && typeof l.target === "object" ? `${l.target.system}:${l.target.id}` : null);
const depsOf = (i) => (i.links || []).filter((l) => l.blocking && targetId(l)).map(targetId);
const matches = (ref, x) => ref === x.id || ref === x.key;
const findIssue = (ref) => S.byId.get(ref) || S.issues.find((x) => matches(ref, x));
const dependentsOf = (i) => S.issues.filter((x) => depsOf(x).some((r) => matches(r, i)));
const openDependents = (i) => (closedCat(catOf(i.status)) ? [] : dependentsOf(i).filter((x) => !closedCat(catOf(x.status))));
const relatesOf = (i) => (i.links || []).filter((l) => !l.blocking && targetId(l)).map(targetId);
function relatedOf(i) {
  const out = relatesOf(i).map(findIssue).filter(Boolean);
  for (const x of S.issues) if (x !== i && !out.includes(x) && relatesOf(x).some((r) => matches(r, i))) out.push(x);
  return out;
}
const externalOf = (i) => (i.links || []).map(extRef).filter(Boolean);
const EDGE_TEXT = { up: "blocks it", down: "waits on it", rel: "related", parent: "parent Issue", sub: "sub-issue", self: "selected Issue" };
// Family edges: every ancestor and descendant of the hovered Issue, so an Epic shows its sub-issues and a sub-issue its Epic.
const descendantsOf = (i) => {
  const out = [], seen = new Set([i.id]);
  const walk = (x) => { for (const c of subsOf(x)) if (!seen.has(c.id)) { seen.add(c.id); out.push(c); walk(c); } };
  walk(i);
  return out;
};
function showEdges(i) {
  clearEdges();
  const mark = (x, kind) => document.querySelectorAll(`[data-id="${CSS.escape(x.id)}"]`).forEach((el) => {
    el.dataset.edge = kind;
    (el.matches(".qrow") ? el.querySelector(".qopen") : el)?.setAttribute("aria-description", EDGE_TEXT[kind]);
  });
  const up = depsOf(i).map(findIssue).filter(Boolean), down = dependentsOf(i), rel = relatedOf(i);
  const anc = ancestors(i).map(findIssue).filter(Boolean), desc = descendantsOf(i);
  anc.forEach((x) => mark(x, "parent"));
  desc.forEach((x) => mark(x, "sub"));
  up.forEach((x) => mark(x, "up"));
  down.forEach((x) => mark(x, "down"));
  rel.forEach((x) => mark(x, "rel"));
  if (up.length || down.length || rel.length || anc.length || desc.length) mark(i, "self");
}
function clearEdges() {
  document.querySelectorAll("[data-edge]").forEach((el) => { delete el.dataset.edge; });
  document.querySelectorAll("[aria-description]").forEach((el) => el.removeAttribute("aria-description"));
}
const edgeHandlers = (i) => ({ onmouseenter: () => showEdges(i), onmouseleave: clearEdges, onfocus: () => showEdges(i), onblur: clearEdges });
const edgeProps = (i) => ({ "data-id": i.id, ...edgeHandlers(i) });

// ---------- dialogs, menus, toast ----------
// Open the shared dialog; when it closes, focus goes back to whatever opened it.
function showDlg(d) {
  const back = document.activeElement;
  d.addEventListener("close", () => { if (back?.isConnected && back !== document.body) back.focus({ preventScroll: true }); }, { once: true });
  d.showModal();
}
function confirmDlg(c) {
  const d = $("dlg");
  return new Promise((res) => {
    d.replaceChildren(
      h("h3", {}, c.title), h("p", {}, c.body),
      h("div", { class: "acts" },
        h("button", { class: "btn", onclick: () => { res(false); d.close(); } }, "Cancel"),
        h("button", { class: "btn primary", autofocus: true, onclick: () => { res(true); d.close(); } }, c.ok)));
    d.onclose = () => res(false);
    showDlg(d);
  });
}
function chooseDlg(i, choices) {
  const d = $("dlg");
  return new Promise((res) => {
    d.replaceChildren(
      h("h3", {}, `Which transition for ${i.key}?`),
      h("p", {}, "More than one transition reaches that column."),
      h("div", { class: "choices" }, choices.map((c) => h("button", { onclick: () => { res(c.transition); d.close(); } }, c.label, h("small", {}, label(c.transition))))),
      h("div", { class: "acts" }, h("button", { class: "btn", onclick: () => { res(null); d.close(); } }, "Cancel")));
    d.onclose = () => res(null);
    showDlg(d);
  });
}
function shortcutsDlg() {
  const d = $("dlg");
  const row = (k, t) => [h("dt", {}, k), h("dd", {}, t)];
  d.replaceChildren(
    h("h3", {}, "Keyboard shortcuts"),
    h("dl", { class: "keys" },
      row("/", "Focus the search box"),
      row("j / k or ↑ / ↓", "Move between Issues"),
      row("← / →", "Move between columns (Columns layout)"),
      row("Enter", "Open the selected Issue"),
      row("m", "Open the move menu"),
      row("Esc", "Close the menu or detail"),
      row("?", "Show this sheet")),
    h("div", { class: "acts" }, h("button", { class: "btn primary", autofocus: true, onclick: () => d.close() }, "Close")));
  d.onclose = null;
  showDlg(d);
}
const planText = (p) => (p.ok ? (p.actions || []).map((a) => a.label).join(" or ") : p.reason);
let menuEl = null, menuAnchor = null;
// Keep the menu in the active top layer; park focus on the Issue before a write rebuilds it.
function focusMenuIssue() {
  (menuAnchor?.closest(".card") || menuAnchor?.closest(".qrow")?.querySelector(".qopen") || menuAnchor?.closest(".detail")?.querySelector("h3"))?.focus({ preventScroll: true });
}
function closeMenu(refocus = true) {
  menuEl?.remove(); menuEl = null;
  if (refocus && menuAnchor?.isConnected) menuAnchor.focus();
  menuAnchor = null;
}
function moveMenu(i, anchor) {
  closeMenu(false);
  menuAnchor = anchor;
  const items = [];
  for (const a of i.stale_actions || []) items.push(h("button", { role: "menuitem", "aria-disabled": String(S.writing), onclick: () => { if (!S.writing) { focusMenuIssue(); closeMenu(false); runStale(i, a); } } }, h("span", { class: "dot", style: { "--c": "var(--stale)" } }), a.label));
  for (const s of S.wf.statuses) {
    if (s.name === i.status) continue;
    const p = i.menu?.[s.name] || { ok: false, reason: "" };
    items.push(h("button", { role: "menuitem", "aria-disabled": String(!p.ok || S.writing), onclick: () => { if (p.ok && !S.writing) { focusMenuIssue(); closeMenu(false); moveToStatus(i, s.name); } } },
      h("span", { class: "dot", style: { "--c": `var(${CAT_VAR[s.category]})` } }), `Move to ${label(s.name)}`, h("small", {}, planText(p))));
  }
  menuEl = h("div", { class: "menu", role: "menu", "aria-label": `Move ${i.key}`,
    onkeydown: (e) => {
      const bs = [...menuEl.querySelectorAll("button")];
      const at = bs.indexOf(document.activeElement);
      const step = { ArrowDown: 1, ArrowUp: -1 }[e.key];
      if (step != null) { e.preventDefault(); bs[(at + step + bs.length) % bs.length]?.focus(); }
      else if (e.key === "Home") { e.preventDefault(); bs[0]?.focus(); }
      else if (e.key === "End") { e.preventDefault(); bs[bs.length - 1]?.focus(); }
      else if (e.key === "Escape") { e.preventDefault(); e.stopPropagation(); closeMenu(); }
    } }, items);
  ($("issue").open ? $("issue") : drawerModal() ? $("drawer") : document.body).append(menuEl);
  const r = anchor.getBoundingClientRect();
  const top = Math.min(r.bottom + 4, innerHeight - menuEl.offsetHeight - 8);
  const left = Math.min(r.left, innerWidth - menuEl.offsetWidth - 8);
  menuEl.style.top = `${Math.max(8, top)}px`;
  menuEl.style.left = `${Math.max(8, left)}px`;
  (menuEl.querySelector('button:not([aria-disabled="true"])') || menuEl.querySelector("button"))?.focus();
}
document.addEventListener("click", (e) => { if (!$("viewoptions").contains(e.target)) $("viewoptions").open = false; if (menuEl && !menuEl.contains(e.target) && !e.target.closest("[data-menu]")) closeMenu(false); });
document.addEventListener("keydown", (e) => {
  if ($("dlg").open || ($("issue").open && !menuEl)) return; // Native dialogs handle their own Esc.
  if (e.key === "Escape") {
    if ($("viewoptions").open) { $("viewoptions").open = false; $("viewoptions").querySelector("summary").focus(); return; }
    if (menuEl) { closeMenu(); return; }
    if ($("drawer").classList.contains("open")) { closeDrawer(); return; }
  }
  if (menuEl) return;
  if (drawerModal()) {
    if (e.key === "Tab") {
      const stops = [...$("drawer").querySelectorAll('button:not(:disabled), a[href], input:not(:disabled), select:not(:disabled), textarea:not(:disabled), summary, [tabindex="0"]')].filter((el) => el.getClientRects().length);
      const at = stops.indexOf(document.activeElement);
      if (at < 0 || (e.shiftKey ? at === 0 : at === stops.length - 1)) {
        e.preventDefault();
        (e.shiftKey ? stops.at(-1) : stops[0])?.focus();
      }
    }
    if (e.key === "/") return; // Search is behind the modal drawer.
  }
  const t = e.target;
  const typing = t instanceof HTMLElement && (t.tagName === "INPUT" || t.tagName === "SELECT" || t.tagName === "TEXTAREA" || t.isContentEditable);
  if (typing) return;
  if (e.key === "/") { e.preventDefault(); $("query").querySelector('input[type="search"]')?.focus(); }
  if (e.key === "?") { e.preventDefault(); shortcutsDlg(); }
});
let toastT;
function toast(msg, err) {
  const t = $("toast");
  ($("issue").open ? $("issue") : document.body).append(t);
  const back = document.activeElement;
  // Dismissing hides the ✕, so hand focus back to where the viewer was (or the stage).
  const dismiss = () => {
    const hadFocus = t.contains(document.activeElement);
    t.className = "toast";
    if (hadFocus) (back?.isConnected && back !== document.body && !t.contains(back) ? back : $("stage")).focus({ preventScroll: true });
  };
  t.className = `toast show${err ? " err" : ""}`;
  t.setAttribute("role", err ? "alert" : "status");
  t.replaceChildren(h("span", {}, msg), ...(err ? [h("button", { "aria-label": "Dismiss", onclick: dismiss }, "✕")] : []));
  clearTimeout(toastT);
  if (!err) toastT = setTimeout(() => (t.className = "toast"), 4000);
}

// ---------- shared visual pieces ----------
function ring(i, size = 26) {
  const who = i.assignee, kind = i.assignee_kind;
  const r = size / 2 - 2.5, c = 2 * Math.PI * r, cs = claimState(i);
  let frac = 1, stroke = "var(--line)", dash = null;
  if (cs === "live") { frac = Math.max(.04, Math.min(1, (new Date(i.lease_until) - now()) / LEASE_MS)); stroke = "var(--live)"; }
  if (cs === "stale") { stroke = "var(--stale)"; dash = "3 3"; }
  const initials = who ? who.slice(0, 2).toUpperCase() : "—";
  const tip = !who ? "Unassigned" : cs === "live" ? `${who} (${kind}), lease until ${clock(i.lease_until)}` : cs === "stale" ? `${who} (${kind}), lease expired` : `${who} (${kind || "human"}), no lease`;
  return h("svg:svg", { class: "ring", width: size, height: size, viewBox: `0 0 ${size} ${size}`, role: "img", "aria-label": tip },
    h("svg:title", {}, tip),
    h("svg:circle", { cx: size / 2, cy: size / 2, r, fill: kind === "agent" ? "var(--surface-2)" : "none", stroke: "var(--line)", "stroke-width": 2 }),
    cs ? h("svg:circle", { cx: size / 2, cy: size / 2, r, fill: "none", stroke, "stroke-width": 2.5, "stroke-linecap": "round",
      "stroke-dasharray": dash || `${c * frac} ${c}`, transform: `rotate(-90 ${size / 2} ${size / 2})` }) : null,
    h("svg:text", { x: "50%", y: "50%", "text-anchor": "middle", "dominant-baseline": "central" }, initials));
}
function typeGlyph(t) {
  const col = `var(--type-${{ "sub-task": "sub" }[t] || t}, var(--ink-3))`;
  const sub = t === "sub-task";
  const shape = t === "epic" ? h("svg:path", { d: "M6 1 L11 6 L6 11 L1 6 Z", fill: col })
    : t === "bug" ? h("svg:circle", { cx: 6, cy: 6, r: 4.5, fill: col })
    : t === "story" ? h("svg:path", { d: "M2.5 1.5 H9.5 V10.5 L6 8 L2.5 10.5 Z", fill: col })
    : h("svg:rect", { x: sub ? 2.5 : 1.5, y: sub ? 2.5 : 1.5, width: sub ? 7 : 9, height: sub ? 7 : 9, rx: 2, fill: col });
  return h("svg:svg", { width: 12, height: 12, viewBox: "0 0 12 12", role: "img", "aria-label": t }, h("svg:title", {}, t), shape);
}
function prioGlyph(p) {
  const n = Math.max(1, 4 - Math.max(0, S.prios.indexOf(p)));
  return h("svg:svg", { width: 14, height: 12, viewBox: "0 0 14 12", role: "img", "aria-label": `${p} priority` }, h("svg:title", {}, `${p} priority`),
    [0, 1, 2, 3].map((b) => h("svg:rect", { x: b * 3.5, y: 9 - b * 2.5, width: 2.5, height: 3 + b * 2.5, rx: .6, fill: b < n ? "var(--ink-2)" : "var(--line)" })));
}
function claimBar(i, pfx = "cb") {
  const cs = claimState(i);
  if (cs === "live") {
    const left = new Date(i.lease_until) - now();
    return h("div", { class: "claimbar live", id: `${pfx}-${i.id}` }, `Claimed by ${i.assignee}, ${ago(left)} left`,
      h("span", { class: "leasebar", title: `Lease until ${clock(i.lease_until)}` }, h("i", { style: { width: `${Math.max(0, Math.min(100, left / LEASE_MS * 100))}%` } })));
  }
  if (cs === "stale") return h("div", { class: "claimbar stale", id: `${pfx}-${i.id}` }, `Stale: ${i.assignee}'s lease expired ${ago(now() - new Date(i.lease_until))} ago`);
  return null;
}
// A Stale card's amber claim bar is its band, so it gets no purple one.
const showsHumanBand = (i) => needsHuman(i) && claimState(i) !== "stale";
const humanBar = (i, pfx = "hb") => (showsHumanBand(i) ? h("div", { class: "humanbar", id: `${pfx}-${i.id}` }, needsHuman(i)) : null);
const humanClass = (i) => (showsHumanBand(i) ? "needs-human" : "");
function badges(i, compact, noClaim) {
  const out = [];
  const cs = claimState(i);
  if (!noClaim) {
    if (cs === "stale") out.push(h("span", { class: "chip stale" }, `Stale ${ago(now() - new Date(i.lease_until))}`));
    else if (cs === "live") out.push(h("span", { class: "chip live" }, compact ? "Claimed" : `Claimed until ${clock(i.lease_until)}`));
  }
  // One chip per Pending reason the planner computed; the chip's title carries the reason text.
  const reasons = i.pending_reasons || [];
  const bl = i.blocking || [];
  for (const r of reasons) {
    if (r.kind === "blocked") out.push(h("span", { class: "chip blocked", title: r.text }, compact && bl.length ? `Blocked by ${bl.length}` : r.text));
    else if (r.kind === "waiting") out.push(h("span", { class: "chip hold", title: r.text }, compact ? "Waiting" : r.text));
  }
  const waits = openDependents(i);
  if (waits.length) out.push(h("span", { class: "chip deps", title: `${waits.map((x) => x.key).join(", ")} wait on this` }, `Blocks ${waits.length}`));
  if (readyForHuman(i)) out.push(h("span", { class: "chip forhuman" }, "For a human"));
  // Stale and Pending cards always show the step a person has to take; elsewhere the humanbar says it.
  if (needsHuman(i) && (compact || claimState(i) === "stale" || i.column === "pending")) out.push(h("span", { class: "chip human", title: needsHuman(i) }, "Needs a human"));
  // Epic Columns cards carry the progress summary in the head chip; compact rows and other parents keep it here.
  if (i.sub_issue_count && (compact || i.type !== "epic")) out.push(h("span", { class: "chip", title: "Sub-issues resolved" }, `${i.resolved_sub_issue_count}/${i.sub_issue_count} done`));
  if (i.parent && !compact) out.push(h("span", { class: "chip", title: "Parent" }, `in ${keyOf(i.parent)}`));
  if (i.eligible_for_close) out.push(h("span", { class: "chip live" }, "Ready to close"));
  if (readyForAgents(i)) out.push(h("span", { class: "chip live" }, "Ready for agents"));
  return out;
}
// ids of the state text a card announces via aria-describedby
function stateIds(i, ...more) {
  const ids = [];
  if (claimState(i)) ids.push(`cb-${i.id}`);
  if (showsHumanBand(i)) ids.push(`hb-${i.id}`);
  ids.push(...more.filter(Boolean));
  return ids.length ? ids.join(" ") : null;
}
function whoEl(i) {
  return h("span", { class: `who ${i.assignee ? "assigned" : "unassigned"}` }, ring(i), h("span", {}, i.assignee ? (i.assignee === S.viewer ? `${i.assignee} (you)` : i.assignee) : "Unassigned"));
}
function moreBtn(i) {
  return h("button", { class: "btn ghost more", "data-menu": "1", "aria-label": `Move ${i.key} to another column`, title: "Move to…", ...writingProps(),
    onclick: (e) => { e.stopPropagation(); if (!S.writing) moveMenu(i, e.currentTarget); } }, "Move");
}
function staleButtons(i) {
  if (claimState(i) !== "stale") return null;
  const acts = i.stale_actions || [];
  return h("div", { class: "staleacts" }, acts.length
    ? acts.map((a) => h("button", { class: a.transition === "claim" ? "btn warn" : "btn", ...writingProps(), onclick: (e) => { e.stopPropagation(); if (!S.writing) runStale(i, a); } }, a.label))
    : h("span", { class: "key" }, "Release it from the CLI."));
}
const dotStyle = (cat) => ({ "--c": `var(${CAT_VAR[cat] || "--cat-todo"})` });

// ---------- detail (drawer in Columns, pane in Queue) ----------
// pfx keeps ids unique: "d" for the drawer, "q" for the Queue pane (both can be in the DOM).
function detailHead(i, extra, pfx) {
  return h("header", { class: "detailhead" },
    h("div", { class: "row" }, typeGlyph(i.type), h("span", { class: "key" }, i.key),
      h("button", { class: "btn primary push", "data-act": "move-menu", "data-menu": "1", ...writingProps(), onclick: (e) => { if (!S.writing) moveMenu(i, e.currentTarget); } }, "Move…"), extra),
    h("h3", { id: `${pfx}title`, tabindex: -1 }, i.title));
}
function detailProps(i, full = false) {
  const cs = claimState(i);
  const lease = cs === "live" ? `Claimed, ${ago(new Date(i.lease_until) - now())} left` : cs === "stale" ? "Lease expired" : null;
  const main = [
    h("dt", {}, "Status"), h("dd", { class: "row" }, h("span", { class: "dot", style: dotStyle(catOf(i.status)) }), label(i.status)),
    h("dt", {}, "Assignee"), h("dd", {}, whoEl(i), lease && h("small", { class: `leaseinfo ${cs}` }, lease)),
    h("dt", {}, "Priority"), h("dd", { class: "row" }, prioGlyph(i.priority), i.priority)];
  return h("dl", { class: full ? "issueprops" : "previewprops" }, main,
    full && [h("dt", {}, "Repository"), h("dd", {}, i.repository || "Board-wide"),
      (i.labels || []).length ? [h("dt", {}, "Labels"), h("dd", {}, i.labels.join(", "))] : null,
      h("dt", {}, "Updated"), h("dd", {}, timeEl(i.updated_at))]);
}
function attentionEl(i) {
  const reasons = [...new Set([needsHuman(i), i.checkpoint?.blocker, ...(i.pending_reasons || []).map(r => r.text)].filter(Boolean))];
  const next = i.checkpoint?.next;
  if (!reasons.length && !next) return null;
  return h("section", { class: "attention" }, h("h4", {}, reasons.length ? "Needs attention" : "Next step"),
    reasons.map(reason => h("p", {}, reason)), next && !reasons.includes(next) ? h("p", {}, next) : null);
}
function subIssueGlyph(i) {
  const category = catOf(i.status);
  return h("svg:svg", { class: `sub-status ${category}`, "data-status": category, width: 18, height: 18, viewBox: "0 0 20 20", "aria-hidden": "true", fill: "none", stroke: "currentColor", "stroke-width": 1.6 },
    h("svg:circle", { cx: 10, cy: 10, r: 7.5, fill: category === "done" ? "currentColor" : "none" }),
    category === "done" ? h("svg:path", { d: "m6.5 10 2.3 2.5 4.8-5", stroke: "var(--surface)", "stroke-linecap": "round", "stroke-linejoin": "round" })
      : category === "canceled" ? h("svg:path", { d: "m7 7 6 6m0-6-6 6", "stroke-linecap": "round" })
      : category === "active" ? h("svg:path", { d: "M10 5a5 5 0 0 1 0 10Z", fill: "currentColor", stroke: "none" }) : null);
}
function subIssuesEl(i) {
  const subs = subsOf(i);
  return subs.length ? h("section", { id: "issue-subs", tabindex: -1 }, h("h4", {}, `Sub-issues (${subs.length})`), h("div", { class: "moves subissues" }, subs.map(s =>
    h("button", { "data-act": `sub-${s.id}`, onclick: () => select(s.id) }, subIssueGlyph(s), `${s.key} ${s.title}`, h("small", {}, label(s.status)))))) : null;
}
function detailEl(i, extra, pfx = "q") {
  return h("div", { class: "detail preview" }, detailHead(i, extra, pfx), detailProps(i), attentionEl(i),
    h("section", { class: "bodyslot", "data-body": i.id }, bodyEls(i)),
    h("p", { class: "detailfoot" }, i.repository || "Board-wide", " · Updated ", timeEl(i.updated_at)));
}
const subsOf = (i) => S.issues.filter((x) => x.parent === i.id);
// Markdown is built with h() only, so Issue text and raw HTML stay text.
// shortcut: a Markdown subset, use a full parser if reference links or complex block nesting are needed.
function mdInline(t) {
  const out = [], re = /\\([\\`*_[\]~|])|`([^`]+)`|\[([^\]]+)\]\((https?:\/\/[^\s)]+)\)|\*\*(.+?)\*\*|__(.+?)__|~~(.+?)~~|\*([^*\s][^*]*)\*|(?<![\w])_([^_\s][^_]*)_(?![\w])/g;
  let last = 0, m;
  while ((m = re.exec(t))) {
    out.push(t.slice(last, m.index));
    out.push(m[1] != null ? m[1] : m[2] != null ? h("code", {}, m[2])
      : m[3] != null ? h("a", { href: m[4], target: "_blank", rel: "noopener noreferrer" }, mdInline(m[3]))
      : m[5] != null || m[6] != null ? h("strong", {}, mdInline(m[5] ?? m[6]))
      : m[7] != null ? h("del", {}, mdInline(m[7])) : h("em", {}, mdInline(m[8] ?? m[9])));
    last = re.lastIndex;
  }
  out.push(t.slice(last));
  return out;
}
function mdEl(src) {
  const root = h("div", { class: "md" }), lines = src.replace(/\r\n?/g, "\n").split("\n");
  const list = /^(\s*)([-*+]|\d+[.)])\s+(.*)$/;
  const cells = line => line.trim().replace(/^\|/, "").replace(/(?<!\\)\|$/, "").split(/(?<!\\)\|/).map(x => x.trim());
  const tableRule = line => cells(line).every(x => /^:?-{3,}:?$/.test(x));
  for (let n = 0; n < lines.length;) {
    const l = lines[n];
    let m;
    if (!l.trim()) { n++; continue; }
    if (/^\s*```/.test(l)) {
      const code = []; n++;
      while (n < lines.length && !/^\s*```/.test(lines[n])) code.push(lines[n++]);
      n++; root.append(h("pre", {}, h("code", {}, code.join("\n"))));
    } else if ((m = /^(#{1,6})\s+(.*)$/.exec(l))) { root.append(h(`h${Math.min(m[1].length + 2, 6)}`, {}, mdInline(m[2]))); n++; }
    else if (/^\s*([-*_])(\s*\1){2,}\s*$/.test(l)) { root.append(h("hr")); n++; }
    else if (/^\s*>/.test(l)) {
      const q = [];
      while (n < lines.length && /^\s*>/.test(lines[n])) q.push(lines[n++].replace(/^\s*>\s?/, ""));
      root.append(h("blockquote", {}, Array.from(mdEl(q.join("\n")).childNodes)));
    } else if (l.includes("|") && n + 1 < lines.length && tableRule(lines[n + 1]) && cells(l).length === cells(lines[n + 1]).length) {
      const headings = cells(l), rules = cells(lines[n + 1]);
      const row = (values, tag) => h("tr", {}, headings.map((_, col) => h(tag, {
        style: { "text-align": rules[col].endsWith(":") ? (rules[col].startsWith(":") ? "center" : "right") : "left" }
      }, mdInline(values[col] || ""))));
      n += 2;
      const rows = [];
      while (n < lines.length && lines[n].trim() && lines[n].includes("|")) rows.push(row(cells(lines[n++]), "td"));
      root.append(h("div", { class: "md-table" }, h("table", {}, h("thead", {}, row(headings, "th")), h("tbody", {}, rows))));
    } else if (list.test(l)) {
      const first = list.exec(l), indent = first[1].length, ordered = /^\d/.test(first[2]);
      const container = h(ordered ? "ol" : "ul", ordered ? { start: parseInt(first[2], 10) } : {});
      while (n < lines.length && (m = list.exec(lines[n])) && m[1].length === indent && /^\d/.test(m[2]) === ordered) {
        const text = m[3], task = /^\[([ xX])\]\s+(.*)$/.exec(text);
        const item = task ? h("li", { class: "md-task" }, h("label", {}, h("input", { type: "checkbox", disabled: true, checked: task[1] !== " " }), mdInline(task[2]))) : h("li", {}, mdInline(text));
        n++;
        const nested = [];
        while (n < lines.length && lines[n].trim() && (lines[n].match(/^\s*/)[0].length > indent)) nested.push(lines[n++].slice(indent + 2));
        if (nested.length) item.append(...mdEl(nested.join("\n")).childNodes);
        container.append(item);
      }
      root.append(container);
    } else {
      const p = [];
      while (n < lines.length && lines[n].trim() && !/^\s*(```|#{1,6}\s|>|[-*+]\s|\d+[.)]\s)/.test(lines[n])) p.push(lines[n++]);
      if (!p.length) p.push(lines[n++]); // a line the block rules above don't consume; avoids an endless loop
      root.append(h("p", {}, mdInline(p.join(" "))));
    }
  }
  return root;
}
// Render blocks first so headings inside fenced code cannot split the overview.
// The overview is the first section (the text before the first heading, or the
// opening heading's section), or the sections an Issue's `overview` Property
// names, in that order; at most 200 words either way.
function overviewEl(body, sections) {
  const blocks = [...mdEl(body).children];
  const isHead = el => /^H[3-6]$/.test(el.tagName);
  const norm = s => String(s).trim().replace(/^[0-9]+[.)]\s*/, "").replace(/\s*:$/, "").toLowerCase();
  const sectionAfter = i => { const rest = blocks.slice(i + 1), end = rest.findIndex(isHead); return end < 0 ? rest : rest.slice(0, end); };
  const names = Array.isArray(sections) ? sections.filter(s => typeof s === "string" && s.trim()) : [];
  const picked = [];
  for (const name of names) {
    const at = blocks.findIndex(el => isHead(el) && norm(el.textContent) === norm(name));
    if (at >= 0 && !picked.some(p => p.at === at)) picked.push({ at, head: blocks[at], content: sectionAfter(at) });
  }
  if (!picked.length) picked.push({ content: blocks.length && isHead(blocks[0]) ? sectionAfter(0) : sectionAfter(-1) });
  const out = h("div", { class: "md overview" });
  let remaining = 200;
  for (const { head, content } of picked) {
    if (!remaining) break;
    if (picked.length > 1 && content.length) out.append(head);
    for (const el of content) {
      if (!remaining) break;
      const words = el.textContent.trim().split(/\s+/);
      if (words.length > remaining) {
        out.append(h("p", {}, words.slice(0, remaining).join(" "), "…"));
        remaining = 0;
        break;
      }
      out.append(el); remaining -= words.length;
    }
  }
  if (!out.children.length) out.append(h("p", { class: "note" }, "Open the issue to read the full description."));
  return out;
}
let issueId = null, issueSig = "", issueBack = null;
function paintIssue() {
  const d = $("issue");
  if (!d.open) return;
  const i = S.byId.get(issueId);
  if (!i) { d.close(); return; }
  const relations = [...subsOf(i), ...depsOf(i).map(findIssue), ...dependentsOf(i), ...relatedOf(i), findIssue(i.parent)].filter(Boolean);
  const sig = drawerSig(i) + JSON.stringify([i.links, i.parent, relations.map(x => [x.id, x.updated_at, x.status, x.title])]);
  if (sig === issueSig) return;
  const saved = saveInner(d);
  const toastEl = $("toast");
  if (d.contains(toastEl)) document.body.append(toastEl);
  if (menuEl && d.contains(menuEl)) closeMenu();
  d.replaceChildren(detailHead(i, h("button", { class: "btn ghost", "data-act": "close-issue", "aria-label": "Close issue", onclick: () => d.close() }, "✕"), "m"),
    h("div", { class: "issuegrid" },
      h("div", { class: "issuenarrative" }, attentionEl(i),
        i.checkpoint?.progress && h("section", {}, h("h4", {}, "Progress"), h("p", { class: "checkpoint-progress" }, i.checkpoint.progress),
          h("small", { class: "note" }, i.checkpoint.by || "", i.checkpoint.at ? ` · ${ago(now() - new Date(i.checkpoint.at))} ago` : "")),
        h("section", { class: "bodyslot", "data-body": i.id, "data-full": "true" }, bodyEls(i, true))),
      h("aside", { class: "issuerail", "aria-label": "Issue properties and relationships" }, h("h4", {}, "Properties"), detailProps(i, true), linksEl(i))));
  issueSig = sig;
  restoreInner(d, saved);
  if (toastEl.classList.contains("show")) d.append(toastEl);
  loadBody(i);
}
function issueDlg(i, section) {
  const d = $("issue");
  closeMenu(false);
  if (!d.open) {
    const back = document.activeElement;
    issueBack = { el: back, act: back.dataset.act };
    d.showModal();
  }
  if (issueId !== i.id) { issueSig = ""; d.scrollTop = 0; }
  issueId = i.id;
  paintIssue();
  const target = section ? $(section) : $("mtitle");
  target?.focus({ preventScroll: true });
  if (section) target?.scrollIntoView({ block: "nearest" });
}
$("issue").addEventListener("close", () => {
  closeMenu(false); issueId = null; issueSig = "";
  if ($("issue").contains($("toast"))) document.body.append($("toast"));
  if (narrow() && S.selected && !$("drawer").classList.contains("open")) select(S.selected, false);
  if (!narrow() && layout() === "queue") closeDrawer(false);
  const back = issueBack, root = narrow() || layout() !== "queue" ? $("drawer") : $("stage");
  const target = back?.el?.isConnected && getComputedStyle(back.el).visibility !== "hidden" && back.el.getClientRects().length ? back.el
    : back?.act ? [...root.querySelectorAll("[data-act]")].find(el => el.dataset.act === back.act) : null;
  (target || root.querySelector("h3") || $("stage")).focus({ preventScroll: true });
  issueBack = null;
});
function bodyEls(i, full = false) {
  const b = S.bodies.get(i.id);
  if (!b || b.version !== i.updated_at) return h("p", { class: "note", role: "status" }, "Loading description and comments…");
  if (b.error) return [h("p", { role: "alert" }, "Could not load the description and comments. Check the Board connection and retry."),
    h("button", { class: "btn", "data-act": "retry-body", onclick: () => { S.bodies.delete(i.id); patchBody(i); loadBody(i); } }, "Retry")];
  const comments = b.comments || [];
  if (full) return [h("h4", { id: "issue-description", tabindex: -1 }, "Description"),
    b.body ? mdEl(b.body) : h("p", { class: "note" }, "No description."), subIssuesEl(i),
    h("section", { id: "issue-comments", tabindex: -1 }, h("h4", {}, `Comments (${comments.length})`),
      comments.length ? comments.map(c => h("article", { class: "comment" }, h("div", { class: "row" }, h("b", {}, c.author), c.created_at ? timeEl(c.created_at) : null), h("div", {}, c.body))) : h("p", { class: "note" }, "No comments yet."))];
  const subs = subsOf(i), blockers = depsOf(i).map(findIssue).filter(x => x && !closedCat(catOf(x.status)));
  const hasLinks = i.parent || (i.links || []).length || dependentsOf(i).length;
  const jump = (title, text, section) => h("button", { "data-act": `open-${section}`, onclick: () => issueDlg(i, section) }, title, h("span", {}, text, " ↗"));
  return [h("h4", {}, "Overview"), b.body ? overviewEl(b.body, b.overview) : h("p", { class: "note" }, "No description."),
    h("button", { class: "seemore", "data-act": "expand-issue", onclick: () => issueDlg(i) }, "See more →"),
    h("div", { class: "detailnav" },
      subs.length ? jump("Sub-issues", `${i.resolved_sub_issue_count}/${subs.length} done`, "issue-subs") : null,
      hasLinks ? jump("Dependencies & links", blockers.length ? `${blockers.length} open ${blockers.length === 1 ? "blocker" : "blockers"}` : "View relationships", "issue-links") : null,
      jump("Comments", String(comments.length), "issue-comments"))];
}
function linksEl(i) {
  const row = (x) => h("button", { "data-act": `link-${x.id}`, onclick: () => select(x.id), onmouseenter: () => showEdges(x), onmouseleave: clearEdges },
    h("span", { class: "dot", style: dotStyle(catOf(x.status)) }), h("span", { class: "key" }, x.key), h("span", { class: "title" }, x.title), h("small", { class: "key" }, label(x.status)));
  const up = depsOf(i).map(findIssue).filter(Boolean), down = dependentsOf(i), rel = relatedOf(i), ext = externalOf(i);
  if (!i.parent && !up.length && !down.length && !rel.length && !ext.length) return null;
  const grp = (title, xs) => (xs.length ? [h("div", { class: "grp" }, title), xs] : null);
  return h("section", { id: "issue-links", tabindex: -1 }, h("h4", {}, "Relationships"), h("div", { class: "links" },
    grp("Parent", i.parent ? [findIssue(i.parent)].filter(Boolean).map(row) : []),
    grp(`Blocked by (${up.filter((x) => !closedCat(catOf(x.status))).length} open)`, up.map(row)),
    grp("Blocks", down.map(row)),
    grp("Relates to", rel.map(row)),
    grp("External", ext.map((e) => h("div", { class: "ext" }, e)))));
}
function patchBody(i) {
  for (const slot of document.querySelectorAll(`.bodyslot[data-body="${CSS.escape(i.id)}"]`)) {
    const saved = saveInner(slot);
    slot.replaceChildren(...[bodyEls(i, slot.dataset.full === "true")].flat(Infinity).filter(Boolean));
    restoreInner(slot, saved);
    if (saved.key && !slot.contains(document.activeElement)) {
      const title = slot.closest("#issue")?.querySelector("#mtitle") || slot.closest(".detail")?.querySelector("h3");
      (slot.querySelector("button") || title)?.focus({ preventScroll: true });
    }
  }
}
async function loadBody(i) {
  const cached = S.bodies.get(i.id);
  if (cached && cached.version === i.updated_at) return;
  try {
    const r = await api(`/api/show/${encodeURIComponent(i.id)}`);
    if (!r.ok) throw new Error(`HTTP ${r.status}`);
    const d = await r.json();
    if (S.byId.get(i.id)?.updated_at !== i.updated_at) return;
    S.bodies.set(i.id, { version: i.updated_at, body: d.body || "", comments: d.comments || [], overview: d.properties?.overview?.sections });
    // Narrow Queue shows the drawer and keeps a hidden pane, so patch every slot for this Issue.
    patchBody(i);
  } catch {
    if (S.byId.get(i.id)?.updated_at !== i.updated_at) return;
    S.bodies.set(i.id, { version: i.updated_at, error: true });
    patchBody(i);
  }
}
const narrow = () => matchMedia("(max-width: 760px)").matches;
const drawerModal = () => narrow() && $("drawer").classList.contains("open");
function syncDrawerModal() {
  const modal = drawerModal();
  const d = $("drawer");
  document.querySelector(".app").inert = modal;
  if (modal) {
    d.setAttribute("role", "dialog");
    d.setAttribute("aria-modal", "true");
    if (!d.contains(document.activeElement) && !$("dlg").open && !$("issue").open) d.querySelector("h3")?.focus();
  } else {
    d.removeAttribute("role");
    d.removeAttribute("aria-modal");
  }
}
matchMedia("(max-width: 760px)").addEventListener("change", syncDrawerModal);
document.addEventListener("focusin", (e) => {
  if (drawerModal() && !$("dlg").open && !$("issue").open && !$("drawer").contains(e.target)) $("drawer").querySelector("h3")?.focus();
});
const closeBtn = () => h("button", { class: "btn ghost push", onclick: closeDrawer, "data-act": "close", "aria-label": "Close" }, "✕");
// What about the open drawer Issue would force a rebuild: version, claim text, write state.
function drawerSig(i) {
  const cs = claimState(i);
  const lease = cs === "live" ? ago(new Date(i.lease_until) - now()) : cs === "stale" ? ago(now() - new Date(i.lease_until)) : "";
  return [i.id, i.updated_at, i.status, i.assignee, cs, lease, i.needs_human || "", i.title, i.sub_issue_count, i.resolved_sub_issue_count, JSON.stringify(i.pending_reasons), S.writing].join("|");
}
function paintCardSelection() {
  document.querySelectorAll("#stage .card").forEach((card) => {
    if (card.dataset.id === S.selected) card.setAttribute("aria-current", "true");
    else card.removeAttribute("aria-current");
  });
}
function select(id, record = true) {
  S.selected = id;
  const i = S.byId.get(id);
  if (!i) return;
  if ($("issue").open) { if (issueId !== id) $("issue").scrollTop = 0; issueId = id; issueSig = ""; }
  paintCardSelection();
  if (layout() === "queue" && !narrow()) { if (record) syncUrl(); render(); return; }
  const d = $("drawer");
  d.replaceChildren(detailEl(i, closeBtn(), "d"));
  S.drawerSig = drawerSig(i);
  d.classList.add("open");
  syncDrawerModal();
  loadBody(i);
  if (!$("issue").open) d.querySelector("h3")?.focus();
  if (record) syncUrl();
  paintIssue();
}
function closeDrawer(record = true) {
  const d = $("drawer");
  const was = d.classList.contains("open");
  d.classList.remove("open");
  syncDrawerModal();
  S.drawerSig = "";
  if (layout() !== "queue") S.selected = null;
  paintCardSelection();
  if (was && S.opener) {
    const back = document.querySelector(`#stage .card[data-id="${CSS.escape(S.opener)}"], #stage .qopen[data-open="${CSS.escape(S.opener)}"]`);
    (back || $("stage")).focus({ preventScroll: true });
    S.opener = null;
  }
  if (record && was) syncUrl();
}

// ---------- filtering ----------
const textMatch = (i, q) => `${i.key} ${i.title} ${(i.labels || []).join(" ")} ${i.assignee || ""}`.toLowerCase().includes(q);
function passFilters(i) {
  const q = S.q.toLowerCase();
  if (q && !textMatch(i, q)) return false;
  if (S.type && i.type !== S.type) return false;
  if (S.repo && (i.repository || "(board-wide)") !== S.repo) return false;
  if (S.who === "~none" && i.assignee) return false;
  if (S.who && S.who !== "~none" && (i.assignee || "") !== (S.who === "~me" ? S.viewer : S.who)) return false;
  if (S.epic && i.id !== S.epic && !ancestors(i).includes(S.epic)) return false;
  if (S.pulse && !PULSES[S.pulse].test(i)) return false;
  return true;
}
// ---------- Closed window (ADR 0023 amendment) ----------
// closedWin is the session override: a spec string ("all" from the older footer) or a custom {from, to}; the saved choice and team default sit behind it.
const cwValid = (v) => typeof v === "string" && (v === "all" || /^[1-9]\d*[hdw]$/.test(v));
function cwSaved() { try { const v = localStorage.getItem(CW_KEY); return cwValid(v) ? v : null; } catch { return null; } }
const cwSpec = () => (typeof S.closedWin === "string" ? S.closedWin : cwSaved() ?? S.teamCw);
function cwLabel(v) {
  const p = CW_PRESETS.find(([k]) => k === v);
  if (p) return p[1];
  const n = parseInt(v, 10);
  const unit = { h: "hour", d: "day", w: "week" }[v.slice(-1)];
  return `Last ${n} ${unit}${n === 1 ? "" : "s"}`;
}
// A closed Issue's moment: resolved_at, else updated_at for Issues closed before it was recorded (ADR 0024).
const closedAt = (i) => new Date(i.resolved_at || i.updated_at);
function inWindow(i) {
  const w = S.closedWin;
  if (w && typeof w === "object") {
    const t = closedAt(i);
    return t >= new Date(`${w.from}T00:00:00`) && t < new Date(`${w.to}T00:00:00`).getTime() + 864e5;
  }
  const spec = cwSpec();
  return spec === "all" || now() - closedAt(i) <= parseInt(spec, 10) * CW_UNIT_MS[spec.slice(-1)];
}
// A text search that matches shows the Issue whatever the window says.
const hiddenOlder = (i) => closedCat(catOf(i.status)) && !S.q && !inWindow(i);
function visible() {
  return S.issues.filter((i) => passFilters(i) && !hiddenOlder(i));
}
const cwText = () => (S.closedWin && typeof S.closedWin === "object" ? `${S.closedWin.from} to ${S.closedWin.to}` : cwLabel(cwSpec()));
// Reveals what the window hides; the URL keeps the choice for reload and history.
const olderFooter = () => { const n = olderCount(); return n ? h("button", { class: "btn ghost older", onclick: () => { S.closedWin = "all"; revealCompleted(); } }, `Show ${n} older completed ${n === 1 ? "Issue" : "Issues"}`) : null; };
const olderCount = () => S.issues.filter((i) => passFilters(i) && hiddenOlder(i)).length;
function setClosedWin(v) {
  if (v === "custom") {
    const iso = (d) => { const z = new Date(d - d.getTimezoneOffset() * 6e4); return z.toISOString().slice(0, 10); };
    S.closedWin = { from: iso(new Date(now() - 7 * 864e5)), to: iso(new Date(now())) };
  } else {
    S.closedWin = null;
    try { localStorage.setItem(CW_KEY, v); } catch {}
  }
  viewChanged();
}
function resetClosedWin() {
  S.closedWin = null;
  try { localStorage.removeItem(CW_KEY); } catch {}
  viewChanged();
}
function renderClosedWin() {
  const custom = S.closedWin && typeof S.closedWin === "object";
  const saved = cwSaved();
  const spec = cwSpec();
  const known = new Set(CW_PRESETS.map(([k]) => k));
  const extras = [...new Set([S.teamCw, saved, spec])].filter((v) => v && !known.has(v));
  const opt = (v, t) => h("option", { value: v, selected: !custom && v === spec }, t);
  const range = (k) => h("input", { type: "date", "aria-label": k === "from" ? "Completed from" : "Completed to", value: S.closedWin[k],
    onchange: (e) => { if (e.target.value) { S.closedWin[k] = e.target.value; viewChanged(); } } });
  $("closedwin").replaceChildren(...[
    h("label", { for: "cwsel" }, "Completed within:"),
    h("select", { id: "cwsel", onchange: (e) => setClosedWin(e.target.value) },
      CW_PRESETS.map(([k, t]) => opt(k, t)),
      extras.map((v) => opt(v, `${cwLabel(v)}${v === S.teamCw ? " (team default)" : ""}`)),
      h("option", { value: "custom", selected: !!custom }, "Custom…")),
    custom ? [range("from"), "–", range("to")] : null,
    custom || saved || S.closedWin ? h("button", { class: "btn ghost", onclick: resetClosedWin, title: `Use the team default (${cwLabel(S.teamCw)})` }, "Use team default") : null,
  ].flat().filter(Boolean));
}
// The header pills; one at a time filters the board.
const PULSES = {
  ready: { text: "Ready", test: (i) => readyForAgents(i) || readyForHuman(i) },
  attention: { text: "Needs attention", test: (i) => !!needsHuman(i) || claimState(i) === "stale" || !!i.eligible_for_close, tone: "warn" },
  agents: { text: "ready for agents", test: readyForAgents },
  forhuman: { text: "ready for a human", test: readyForHuman },
  human: { test: (i) => !!needsHuman(i), tone: "human" },
  active: { text: "active", test: (i) => catOf(i.status) === "active" },
  claimed: { text: "claimed", test: (i) => claimState(i) === "live" },
  stale: { text: "stale", test: (i) => claimState(i) === "stale", tone: "warn" },
  close: { text: "ready to close", test: (i) => !!i.eligible_for_close },
};
const byPrio = (a, b) => S.prios.indexOf(a.priority) - S.prios.indexOf(b.priority) || (a.key < b.key ? -1 : 1);

const byKey = (a, b) => a.key < b.key ? -1 : a.key > b.key ? 1 : 0;
function byColumnSort(a, b) {
  let order = 0;
  if (S.sort === "default") order = S.prios.indexOf(a.priority) - S.prios.indexOf(b.priority);
  else if (S.sort === "key") order = a.key.localeCompare(b.key, undefined, { numeric: true });
  else if (S.sort === "title") order = a.title.toLowerCase().localeCompare(b.title.toLowerCase());
  else if (S.sort === "priority") {
    const rank = (i) => { const n = S.columnPrios.indexOf(i.priority); return n < 0 ? S.columnPrios.length : n; };
    order = rank(a) - rank(b);
  } else {
    const field = S.sort === "updated" ? "updated_at" : "created_at";
    const x = Date.parse(a[field]), y = Date.parse(b[field]);
    if (!Number.isFinite(x) || !Number.isFinite(y)) return (Number.isFinite(x) ? -1 : Number.isFinite(y) ? 1 : 0) || byKey(a, b);
    order = x - y;
  }
  return order * (S.sortOrder === "desc" ? -1 : 1) || byKey(a, b);
}

// ---------- drag and drop (targets and reasons come from each Issue's `moves`) ----------
let dragId = null;
function dragStart(e, i) {
  dragId = i.id; e.dataTransfer.effectAllowed = "move"; e.dataTransfer.setData("text/plain", i.key);
  e.currentTarget.classList.add("dragging");
  closeMenu(false);
  document.querySelectorAll("[data-drop]").forEach((z) => {
    const col = z.dataset.drop, same = col === i.column;
    const p = i.moves?.[col] || { ok: false, reason: "" };
    z.classList.toggle("target", !!p.ok);
    z.classList.toggle("nope", !p.ok && !same);
    const why = z.querySelector(".why"); if (why) why.textContent = p.ok || same ? "" : p.reason;
  });
}
function dragEnd(e) {
  dragId = null; e.currentTarget.classList.remove("dragging");
  document.querySelectorAll("[data-drop]").forEach((z) => { z.classList.remove("target", "nope", "over"); const why = z.querySelector(".why"); if (why) why.textContent = z.dataset.idle || ""; });
}
function dropZone(el, colId) {
  el.dataset.drop = colId;
  el.addEventListener("dragover", (e) => { if (el.classList.contains("target")) { e.preventDefault(); el.classList.add("over"); } });
  el.addEventListener("dragleave", () => el.classList.remove("over"));
  el.addEventListener("drop", (e) => { e.preventDefault(); const i = S.byId.get(dragId); if (i && el.classList.contains("target")) moveToColumn(i, colId); });
  return el;
}
function draggableProps(i) {
  const movable = !claimState(i) && !(i.pending_reasons || []).some((r) => r.kind === "blocked") && !S.writing;
  return { draggable: movable ? "true" : "false", ondragstart: movable ? (e) => dragStart(e, i) : null, ondragend: movable ? dragEnd : null };
}
const stateClass = (i) => ({ live: "is-live", stale: "is-stale" })[claimState(i)] || "";

// ---------- Columns layout ----------
function cardEl(i, col, deck) {
  const cancelled = catOf(i.status) === "canceled";
  const epic = i.type === "epic";
  // In Pending, "Status: ready" so the chip is not read as the Ready condition.
  // An epic's chip reports its descendants' progress; the epic has no status of its own to flag.
  const chip = cancelled ? "Cancelled" : epic || col.id !== "pending" && i.status === col.home ? null : col.id === "pending" ? statusText(i) : label(i.status);
  const foot = badges(i, false, true);
  const badgeId = foot.length ? `bd-${i.id}` : null;
  const why = !epic && col.id === "ready" ? notReadyReason(i) : null;
  const whyId = why ? `nr-${i.id}` : null;
  const open = () => { S.opener = i.id; select(i.id); };
  // Cards always open details; the separate Deck control handles disclosure.
  const deckNote = deck ? `, deck of ${deck.n} more ${deck.n === 1 ? "card" : "cards"}, ${deck.open ? "spread" : "closed"}` : "";
  return h("article", { class: `card ${epic ? "epic" : ""} ${stateClass(i)} ${humanClass(i)} ${cancelled ? "cancelled" : ""} ${S.writeId === i.id ? "busy" : ""}`, tabindex: 0,
    "aria-label": `${i.key}: ${i.title}${deckNote}`, "aria-describedby": stateIds(i, whyId, badgeId),
    ...edgeProps(i), ...draggableProps(i),
    onclick: open,
    onkeydown: (e) => { if (e.target !== e.currentTarget) return; if (e.key === "Enter") open(); if (e.key === "m") moveMenu(i, e.currentTarget); } },
    claimBar(i), humanBar(i),
    h("div", { class: "head" }, typeGlyph(i.type), h("span", { class: "key" }, i.key), prioGlyph(i.priority),
      epic && i.sub_issue_count ? h("span", { class: "chip epicprog", title: "Sub-issues resolved" }, `${i.resolved_sub_issue_count || 0}/${i.sub_issue_count}`) : chip ? h("span", { class: "chip status" }, chip) : null,
      moreBtn(i)),
    h("div", { class: "title" }, i.title),
    why ? h("div", { class: "notready", id: whyId }, `Not ready: ${why}`) : null,
    h("div", { class: "cardfooter" }, h("div", { class: "foot" }, whoEl(i)),
      foot.length ? h("div", { class: "foot", id: badgeId }, foot) : null,
      staleButtons(i)),
    deck?.control);
}
const statusText = (i) => `Status: ${label(i.status).toLowerCase()}`;
// Why a card in the Ready column is not in `orbit ready`; null when it is, or when its For a human tag says so.
function notReadyReason(i) {
  if (i.ready) return null;
  const has = (l) => (i.labels || []).includes(l);
  if (has("needs-triage")) return "needs triage";
  if (has("needs-info")) return "needs info";
  if (has("ready-for-human")) return readyForHuman(i) ? null : "for a human";
  const subs = i.open_sub_issue_count || 0;
  if (subs) return `${subs} open sub-${subs === 1 ? "issue" : "issues"}`;
  if (i.assignee) return `assigned to ${i.assignee}`;
  return "not in the agents' queue";
}
// Arrow keys (or j/k) walk the grid of cards; Enter opens, m opens the move menu.
function colsKeys(e) {
  const card = e.target.closest?.(".card");
  if (!card || e.target !== card) return;
  const list = card.closest(".list");
  const cards = [...list.querySelectorAll(".card")];
  const at = cards.indexOf(card);
  const step = { ArrowDown: 1, ArrowUp: -1, j: 1, k: -1 }[e.key];
  if (step != null) { e.preventDefault(); (cards[at + step] || card).focus(); return; }
  const side = { ArrowRight: 1, ArrowLeft: -1 }[e.key];
  if (side != null) {
    e.preventDefault();
    const cols = [...document.querySelectorAll(".col")];
    const ci = cols.indexOf(card.closest(".col"));
    for (let n = ci + side; n >= 0 && n < cols.length; n += side) {
      const next = cols[n].querySelectorAll(".card");
      if (next.length) { next[Math.min(at, next.length - 1)].focus(); return; }
    }
  }
}
// ---------- Decks (ADR 0023 amendment) ----------
// Per lane: a card whose Parent is not in the lane is a top; descendants reached through lane Parents ride beneath it.
// shortcut: a Parent cycle would hide its members; orbit rejects cycles, so no guard here.
function deckSlots(items) {
  const inLane = new Set(items.map((i) => i.id)), kids = new Map();
  const inChain = (i) => i.parent && inLane.has(i.parent);
  for (const i of items) if (inChain(i)) kids.set(i.parent, [...(kids.get(i.parent) || []), i]);
  const walk = (p, depth) => (kids.get(p.id) || []).flatMap((c) => [{ i: c, depth }, ...walk(c, depth + 1)]);
  return items.filter((i) => !inChain(i)).map((top) => ({ top, members: walk(top, 1) }));
}
function toggleDeck(id, open) {
  S.spread.set(id, !open);
  render();
  (document.querySelector(`.deckcount[data-deck="${CSS.escape(id)}"]`) || document.querySelector(`.card[data-id="${CSS.escape(id)}"]`))?.focus({ preventScroll: true });
}
function deckEl({ top, members }, col, forceOpen = false) {
  if (!members.length) return cardEl(top, col);
  const q = S.q.toLowerCase(), n = members.length;
  const open = forceOpen || (S.spread.get(top.id) ?? (q !== "" && members.some((m) => textMatch(m.i, q))));
  const info = { n, open, toggle: () => toggleDeck(top.id, open) };
  const count = `${n} more ${n === 1 ? "card" : "cards"}`;
  const action = `${top.key}: ${open ? "Collapse" : "Expand"} deck (${count})`;
  info.control = !forceOpen && h("button", { class: "deckcount", "data-deck": top.id, "aria-expanded": String(open),
    "aria-label": action, title: action, onclick: (e) => { e.stopPropagation(); info.toggle(); } },
    h("svg:svg", { width: 16, height: 16, viewBox: "0 0 16 16", "aria-hidden": "true", fill: "none", stroke: "currentColor", "stroke-width": 1.8, "stroke-linecap": "round", "stroke-linejoin": "round" },
      h("svg:path", { d: open ? "m4 10 4-4 4 4" : "m4 6 4 4 4-4" })));
  if (open) {
    return h("div", { class: "deck open", role: "group", "aria-label": `${top.key} deck` }, cardEl(top, col, info),
      members.map(({ i, depth }) => h("div", { class: "deckmember", style: { "--depth": depth } }, cardEl(i, col))));
  }
  const hidden = members.map((m) => m.i);
  const human = hidden.filter(showsHumanBand), stale = hidden.filter((i) => claimState(i) === "stale");
  return h("div", { class: `deck ${human.length ? "needs-human" : ""}` }, cardEl(top, col, info),
    human.length ? h("div", { class: "humanbar" }, `Needs a human: ${human.map((i) => i.key).join(", ")}`) : null,
    stale.length ? h("div", { class: "claimbar stale" }, `Stale: ${stale.map((i) => i.key).join(", ")}`) : null);
}
// Default keeps Epic anchors first; explicit sorts position groups by their Parent.
function columnCells(items, col) {
  if (S.decks) return deckSlots(items)
    .sort((a, b) => S.sort === "default" ? (b.top.type === "epic") - (a.top.type === "epic") : byColumnSort(a.top, b.top))
    .map((s) => deckEl(s, col));
  const slots = deckSlots(items).filter((s) => s.top.type === "epic");
  const piled = new Set(slots.flatMap((s) => [s.top.id, ...s.members.map((m) => m.i.id)]));
  const cells = [...slots, ...items.filter((i) => !piled.has(i.id)).map((top) => ({ top, members: [] }))];
  if (S.sort !== "default") cells.sort((a, b) => byColumnSort(a.top, b.top));
  return cells.map((s) => deckEl(s, col, true));
}
function renderColumns(stage, list) {
  const cols = columns().map((col) => {
    const items = list.filter((i) => i.column === col.id).sort(byColumnSort);
    const style = { "--c": col.color };
    const autoCollapsed = S.collapseEmpty && !items.length && !S.expandedEmpty.has(col.id);
    if (isCollapsed(col.id) || autoCollapsed) {
      const show = () => { S.expandedEmpty.add(col.id); setCollapsed(col.id, false); render(); document.querySelector(`[data-drop="${CSS.escape(col.id)}"] .lanehide`)?.focus(); };
      return dropZone(h("section", { class: "col collapsed", style, "aria-label": `${col.name}, ${items.length} Issues` },
        h("button", { class: "colbtn", onclick: show, "aria-label": `${col.name}, ${items.length} Issues, show` },
          h("div", { class: "vlabel" }, `${col.name} ${items.length}`))), col.id);
    }
    const idle = col.id === "pending" && !items.length ? "Nothing is pending." : "";
    const zone = dropZone(h("section", { class: "col", style, "aria-label": col.name },
      h("header", {}, h("h2", {}, col.name),
        h("span", { class: "n" }, col.id === "ready" ? `${items.length} total` : items.length),
        h("button", { class: "btn ghost push lanehide", "aria-label": `Hide ${col.name} lane`, onclick: () => { setCollapsed(col.id, true); render(); document.querySelector(`[data-drop="${CSS.escape(col.id)}"] .colbtn`)?.focus(); } }, "Hide")),
      col.id === "ready" ? h("p", { class: "readiness" }, `${items.filter(readyForAgents).length} ready for agents · ${items.filter(readyForHuman).length} ready for a human`) : null,
      h("p", { class: "why" }, idle),
      h("div", { class: "list" }, columnCells(items, col), col.id === "done" ? olderFooter() : null)), col.id);
    zone.dataset.idle = idle;
    return zone;
  });
  stage.replaceChildren(h("div", { class: "cols", onkeydown: colsKeys }, cols));
}

// ---------- Queue layout ----------
function renderQueue(stage, list) {
  // The summary and first section share one predicate, including Pending and close candidates.
  const human = list.filter(PULSES.attention.test);
  const rest = list.filter((i) => !human.includes(i));
  const inCol = (id) => rest.filter((i) => i.column === id);
  const sections = [
    ["Needs attention", "Take the step named on each Issue: help a person, recover a stale claim, or close resolved work.", human.sort(byPrio)],
    ["In progress", "Being worked by agents or people. Issues needing attention are listed above.", rest.filter((i) => catOf(i.status) === "active").sort(byPrio)],
    ["Up next", "Workflow Ready status; eligibility is shown on each Issue. For a human marks work for a person.", inCol("ready").sort((a, b) => readyForAgents(b) - readyForAgents(a) || readyForHuman(b) - readyForHuman(a) || byPrio(a, b))],
    ["Pending", "Held by a blocker, an external wait, or a step for a person.", inCol("pending").sort(byPrio)],
    ["Backlog", "Parked on purpose. Promote to make them ready.", inCol("backlog").sort(byPrio)],
    ["Closed recently", `Completed within: ${cwText()}.`, inCol("done").sort((a, b) => closedAt(b) - closedAt(a))],
  ];
  const completed = sections.at(-1)[2];
  const historyOpen = S.showCompleted || !!S.q;
  // A copied link or restored selection may point beyond the first page.
  const selectedIndex = completed.findIndex((i) => i.id === S.selected);
  if (historyOpen && selectedIndex >= S.queueLimit) S.queueLimit = Math.ceil((selectedIndex + 1) / QUEUE_PAGE_SIZE) * QUEUE_PAGE_SIZE;
  const renderedSections = sections.map(([title, hint, xs]) => [title, hint,
    title === "Closed recently" ? (historyOpen ? xs.slice(0, S.queueLimit) : []) : xs]);
  const flat = renderedSections.flatMap((s) => s[2]);
  if (!S.selected || !flat.some((i) => i.id === S.selected)) S.selected = flat[0]?.id || null;
  const older = olderCount();
  const rows = renderedSections.filter((s) => s[2].length || (s[0] === "Closed recently" && (completed.length || older))).map(([title, hint, xs]) => h("section", { class: "qsec", "data-section": title },
    h("h2", {}, title, h("span", { class: "n" }, title === "Closed recently" ? completed.length : xs.length)), h("p", { class: "hint" }, hint),
    title === "Closed recently" ? [
      S.q ? h("p", { class: "hint" }, "Completed matches are shown while searching.") : h("button", { class: "btn historytoggle", "aria-expanded": String(historyOpen), "aria-controls": "completedrows", onclick: () => {
        if (!historyOpen) { revealCompleted(); return; }
        S.showCompleted = false;
        if (closedCat(catOf(S.byId.get(S.selected)?.status))) S.selected = null;
        S.queueLimit = QUEUE_PAGE_SIZE;
        viewChanged(); document.querySelector(".historytoggle")?.focus({ preventScroll: true });
      } }, historyOpen ? "Hide completed history" : `Show ${completed.length} completed ${completed.length === 1 ? "Issue" : "Issues"}`),
      olderFooter(),
    ] : null,
    h("div", { id: title === "Closed recently" ? "completedrows" : null, hidden: title === "Closed recently" && !historyOpen }, xs.map((i) => {
      const sel = S.selected === i.id;
      // The badges sit inside the button (its name); describe it only with what lives outside it.
      const humanId = needsHuman(i) ? `qh-${i.id}` : null;
      return h("div", { class: `qrow ${stateClass(i)} ${humanClass(i)}`, ...edgeProps(i) },
        h("button", { class: "qopen", "data-open": i.id, tabindex: sel ? 0 : -1, "aria-current": sel ? "true" : null, ...edgeHandlers(i),
          "aria-describedby": humanId,
          onclick: () => { S.opener = i.id; select(i.id); } },
          h("span", { class: "keycell", title: i.key }, prioGlyph(i.priority), h("span", { class: "key" }, i.key)),
          h("span", { class: "title", title: i.title }, typeGlyph(i.type), " ", i.title,
            i.column === "ready" && notReadyReason(i) ? h("small", { class: "queuereason" }, `Not ready: ${notReadyReason(i)}`) : null),
          h("span", { class: "badges" }, badges(i, true)),
          whoEl(i)),
        humanId ? h("span", { class: "sr-only", id: humanId }, needsHuman(i)) : null,
        h("button", { class: "statusbtn", "data-menu": "1", style: dotStyle(catOf(i.status)), "aria-label": `${i.key}: ${label(i.status)}, move`, ...writingProps(),
          onclick: (e) => { e.stopPropagation(); if (!S.writing) moveMenu(i, e.currentTarget); } }, h("span", { class: "dot" }), i.column === "pending" ? statusText(i) : label(i.status)));
    })),
    title === "Closed recently" && historyOpen && completed.length > xs.length ? h("button", { class: "btn loadcompleted", onclick: () => {
      const first = completed[xs.length];
      S.queueLimit += QUEUE_PAGE_SIZE; S.selected = first.id; render();
      const row = document.querySelector(`.qopen[data-open="${CSS.escape(first.id)}"]`);
      row?.focus({ preventScroll: true });
      toast(`Showing ${Math.min(S.queueLimit, completed.length)} of ${completed.length} completed Issues`);
    } }, `Load ${Math.min(QUEUE_PAGE_SIZE, completed.length - xs.length)} more completed Issues (${xs.length} of ${completed.length} shown)`) : null));
  const selIssue = S.byId.get(S.selected);
  const empty = h("p", { class: "qempty" }, "No Issues match these filters.",
    activeFilters() ? h("div", {}, h("button", { class: "btn", onclick: clearFilters }, "Clear filters")) : null);
  stage.replaceChildren(h("div", { class: "queue" },
    h("div", { class: "qlist", "aria-label": "Issues", onkeydown: qKeys }, rows.length ? rows : empty),
    h("div", { class: "qdetail" }, selIssue ? detailEl(selIssue) : h("p", { class: "qempty" }, "Select an Issue."))));
  if (selIssue) loadBody(selIssue);
}
function qKeys(e) {
  const inRow = e.target.closest?.(".qrow");
  if (!inRow) return;
  const btns = [...document.querySelectorAll(".qopen")];
  const ids = btns.map((b) => b.dataset.open);
  const at = ids.indexOf(S.selected);
  const go = (n) => {
    e.preventDefault();
    S.selected = ids[Math.max(0, Math.min(ids.length - 1, at + n))];
    syncUrl(); render();
    document.querySelector('.qopen[aria-current="true"]')?.focus();
  };
  if (e.key === "j" || e.key === "ArrowDown") go(1);
  if (e.key === "k" || e.key === "ArrowUp") go(-1);
  // Enter is the button's native click; ←/→ have no meaning in a single list.
  if ((e.key === "ArrowLeft" || e.key === "ArrowRight") && e.target.classList.contains("qopen")) e.preventDefault();
  if (e.key === "m") {
    const row = document.querySelector('.qopen[aria-current="true"]')?.closest(".qrow");
    if (row) moveMenu(S.byId.get(S.selected), row.querySelector(".statusbtn") || row.querySelector(".qopen"));
  }
}

// ---------- chrome: pulse counts and filters ----------
function paintFilterSummary() {
  const count = [S.q, S.type, S.repo, S.who, S.epic, S.pulse].filter(Boolean).length;
  $("filtertoggle").textContent = count ? `Filters · ${count} active` : "Filters";
  $("clearfilters").hidden = !count;
}
function renderControls() {
  const all = S.issues;
  const counter = (k, title) => {
    const p = PULSES[k], n = all.filter(p.test).length;
    const text = k === "human" ? `${n === 1 ? "needs" : "need"} a human` : p.text;
    return h("button", { class: n && p.tone ? p.tone : "", "aria-pressed": String(S.pulse === k), onclick: () => { S.pulse = S.pulse === k ? "" : k; viewChanged(); } }, h("b", {}, n), " ", title || text);
  };
  $("summaries").replaceChildren(...[["agents", "Ready for agents"], ["forhuman", "Ready for a human"], ["active", "Active"], ["attention", "Needs attention"]].map(([k, title]) => counter(k, title)));
  $("pulse").replaceChildren(...["ready", "human", "claimed", "stale", "close"].map((k) => counter(k)));
  $("me").replaceChildren(ring({ assignee: S.viewer, assignee_kind: "human" }), `Acting as ${S.viewer}`);
  // Rebuilding the filters while the viewer types would drop focus and the caret.
  renderClosedWin();
  if ($("filters").contains(document.activeElement)) return;
  const opt = (v, t, cur) => h("option", { value: v, selected: v === cur }, t);
  const types = [...new Set(all.map((i) => i.type))].sort();
  const repos = [...new Set(all.map((i) => i.repository || "(board-wide)"))].sort();
  const epics = all.filter((i) => i.type === "epic").sort(byPrio);
  if (!$("query").contains(document.activeElement)) $("query").replaceChildren(
    h("input", { type: "search", placeholder: "Filter by key, title, label", value: S.q, "aria-label": "Filter", oninput: (e) => { S.q = e.target.value; viewChanged("replace"); } }));
  $("filters").replaceChildren(
    h("select", { "aria-label": "Type", onchange: (e) => { S.type = e.target.value; viewChanged(); } }, opt("", "All types", S.type), types.map((t) => opt(t, t, S.type))),
    h("select", { "aria-label": "Assignee", onchange: (e) => { S.who = e.target.value; viewChanged(); } },
      opt("", "All assignees", S.who), opt("~me", `Me (${S.viewer})`, S.who), opt("~none", "Unassigned", S.who),
      ["agent", "human"].map((kind) => {
        const names = [...new Set(all.filter((i) => i.assignee && i.assignee !== S.viewer && (i.assignee_kind || "human") === kind).map((i) => i.assignee))].sort();
        return names.length ? h("optgroup", { label: kind === "agent" ? "Agents" : "People" }, names.map((n) => opt(n, n, S.who))) : null;
      })),
    h("select", { "aria-label": "Repository", onchange: (e) => { S.repo = e.target.value; viewChanged(); } }, opt("", "All repositories", S.repo), repos.map((r) => opt(r, r, S.repo))),
    h("select", { "aria-label": "Epic", onchange: (e) => { S.epic = e.target.value; viewChanged(); } }, opt("", "All epics", S.epic),
      epics.map((x) => opt(x.id, `${x.key} ${x.title.length > 40 ? `${x.title.slice(0, 40)}…` : x.title}`, S.epic))));
}

// Empty states describe the whole Board before the viewer drills into completed work.
function boardEmpty(list) {
  if (activeFilters()) return list.length ? null : h("section", { class: "boardempty" },
    h("h2", {}, "No Issues match these filters."),
    h("p", {}, `Completed within: ${cwText()}. Text search also includes older completed Issues.`),
    h("button", { class: "btn", onclick: clearFilters }, "Clear filters"));
  if (S.showCompleted || S.issues.some((i) => !closedCat(catOf(i.status)))) return null;
  const recent = S.issues.filter((i) => closedCat(catOf(i.status)) && inWindow(i)).length;
  return h("section", { class: "boardempty" }, h("h2", {}, "All caught up"),
    h("p", {}, `${recent} completed recently · Completed within: ${cwText()}.`),
    recent ? h("button", { class: "btn primary", onclick: revealCompleted }, "View completed") : olderFooter());
}

// Reveal and position completed work after render has restored the old scroll position.
function revealCompleted() {
  S.showCompleted = true;
  S.queueLimit = QUEUE_PAGE_SIZE;
  setCollapsed("done", false);
  const first = visible().filter((i) => i.column === "done").sort((a, b) => closedAt(b) - closedAt(a))[0];
  if (layout() === "queue" && first) S.selected = first.id;
  viewChanged();
  const target = document.querySelector('#stage .col[data-drop="done"] .card, #completedrows .qopen');
  (target || document.querySelector('.historytoggle'))?.focus({ preventScroll: true });
  target?.scrollIntoView({ block: "nearest", inline: "nearest" });
}

// ---------- focus / scroll preservation ----------
// A re-render replaces the stage; keep the viewer's scroll positions and focused card or row.
const scrollKey = (el) => `${el.className}|${el.closest("[data-drop]")?.dataset.drop || el.querySelector("[data-body]")?.dataset.body || ""}`;
// A stable handle for a focusable element inside a rebuilt container.
const focusKey = (a) => [a.tagName, a.dataset.act || "", a.getAttribute("aria-label") || "", a.className, a.textContent.trim().slice(0, 40)].join("|");
function saveView() {
  const a = document.activeElement;
  const focus = a && $("stage").contains(a) && a.matches(".card, .qopen") ? a.dataset.id || a.dataset.open : null;
  const scroll = new Map([...document.querySelectorAll("#stage .cols, #stage .list, #stage .qlist, #stage .qdetail")].map((el) => [scrollKey(el), [el.scrollLeft, el.scrollTop]]));
  const control = a && $("stage").contains(a) && !a.closest(".qdetail") && a.matches("button:not(.qopen)") ? focusKey(a) : null;
  return { focus, control, scroll };
}
function restoreView({ focus, control, scroll }) {
  for (const el of document.querySelectorAll("#stage .cols, #stage .list, #stage .qlist, #stage .qdetail")) {
    const at = scroll.get(scrollKey(el));
    if (at) [el.scrollLeft, el.scrollTop] = at;
  }
  if (control) {
    for (const button of $("stage").querySelectorAll("button")) if (focusKey(button) === control) { button.focus({ preventScroll: true }); break; }
  }
  if (focus) $("stage").querySelector(`.card[data-id="${CSS.escape(focus)}"], .qopen[data-open="${CSS.escape(focus)}"]`)?.focus({ preventScroll: true });
}
// Focused control inside a rebuilt pane (drawer or Queue detail): match it again and keep scrollTop.
function saveInner(root) {
  const a = document.activeElement;
  const inRoot = root.contains(a) && a !== root && a !== document.body;
  return { key: inRoot ? focusKey(a) : null, top: root.scrollTop };
}
function restoreInner(root, saved) {
  root.scrollTop = saved.top;
  if (!saved.key) return;
  for (const el of root.querySelectorAll("button, a, input, summary, [tabindex]")) {
    if (focusKey(el) === saved.key) { el.focus({ preventScroll: true }); return; }
  }
  // The control is gone (say the move it ran succeeded): land on the title, not <body>.
  root.querySelector("h3[tabindex]")?.focus({ preventScroll: true });
}

function render(flashId) {
  if (!S.wf) return;
  paintFilterSummary();
  const v = layout();
  $("layout").replaceChildren(...Object.entries(LAYOUTS).map(([k, name]) => h("button", { role: "radio", "aria-checked": String(k === v), onclick: () => setLayout(k) }, name)));
  $("collapseempty").checked = S.collapseEmpty;
  $("collapseempty").disabled = v === "queue";
  $("sort").value = S.sort;
  $("sort").title = S.sort === "default" ? "Board order keeps Epic groups first, then sorts by priority." : "";
  [...$("sortorder").options].forEach((option, n) => {
    const text = `${n ? "↓ Desc" : "↑ Asc"} · ${SORT_DIRECTIONS[S.sort][n]}`;
    if (option.textContent !== text) option.textContent = text;
    option.title = `${n ? "Descending" : "Ascending"}: ${SORT_DIRECTIONS[S.sort][n]}`;
  });
  $("sort").disabled = v === "queue";
  $("sortorder").value = S.sortOrder;
  $("sortorder").disabled = v === "queue";
  $("decks").checked = S.decks;
  $("decks").disabled = v === "queue";
  $("viewoptionshint").hidden = v !== "queue";
  const list = visible();
  const view = saveView();
  const d = $("drawer");
  const dOpen = S.selected && d.classList.contains("open");
  // The Queue detail pane lives inside the stage; save its inner focus too.
  const qdetail = document.querySelector("#stage .qdetail");
  const qFocus = qdetail ? saveInner(qdetail) : null;
  const dFocus = dOpen ? saveInner(d) : null;
  const empty = boardEmpty(list);
  if (empty) $("stage").replaceChildren(empty);
  else if (v === "queue") renderQueue($("stage"), list); else renderColumns($("stage"), list);
  if (qFocus && qFocus.key) {
    const pane = document.querySelector("#stage .qdetail");
    if (pane) restoreInner(pane, qFocus);
  }
  if (dOpen) {
    const i = S.byId.get(S.selected);
    if (i) {
      const sig = drawerSig(i);
      if (sig !== S.drawerSig) {
        d.replaceChildren(detailEl(i, closeBtn(), "d"));
        S.drawerSig = sig;
        restoreInner(d, dFocus);
      }
      loadBody(i);
    } else closeDrawer(false);
  }
  paintCardSelection();
  paintIssue();
  restoreView(view);
  if (flashId) document.querySelector(`[data-id="${CSS.escape(flashId)}"]`)?.classList.add("flash");
  setBanner(S.error);
  if (!restoringUrl) syncUrl("replace");
}

// ---------- layout switch ----------
function setLayout(name) {
  try { localStorage.setItem("orbit.layout", name); } catch {}
  S.layout = name;
  closeDrawer(false); closeMenu(false); viewChanged();
}

// ---------- URL view state: explicit actions push; typing and snapshot normalization replace ----------
let urlInitialized = false, restoringUrl = false;
const URL_FILTERS = { q: "q", type: "type", who: "assignee", repo: "repository", epic: "epic", pulse: "pulse" };
function syncUrl(mode = "push") {
  if (restoringUrl || !S.wf) return;
  const u = new URL(location.href);
  for (const key of [...Object.values(URL_FILTERS), "layout", "sort", "order", "window", "from", "to", "issue", "detail", "completed", "token"]) u.searchParams.delete(key);
  u.searchParams.set("layout", layout());
  u.searchParams.set("sort", S.sort);
  u.searchParams.set("order", S.sortOrder);
  for (const [key, param] of Object.entries(URL_FILTERS)) if (S[key]) u.searchParams.set(param, S[key]);
  const custom = S.closedWin && typeof S.closedWin === "object";
  u.searchParams.set("window", custom ? "custom" : cwSpec());
  if (custom) { u.searchParams.set("from", S.closedWin.from); u.searchParams.set("to", S.closedWin.to); }
  if (S.selected && S.byId.has(S.selected)) u.searchParams.set("issue", S.selected);
  if ($("drawer").classList.contains("open")) u.searchParams.set("detail", "1");
  if (S.showCompleted) u.searchParams.set("completed", "1");
  if (u.href !== location.href) history[mode === "replace" ? "replaceState" : "pushState"](null, "", u);
}
function viewChanged(mode = "push") {
  syncUrl(mode);
  renderControls(); render();
}
function restoreUrl() {
  restoringUrl = true;
  try {
    const p = new URLSearchParams(location.search);
    closeMenu(false); closeDrawer(false);
    let savedSort;
    try { savedSort = localStorage.getItem(`orbit.sort:${S.boardId}`); } catch {}
    const [savedField, savedOrder] = (savedSort || "").split(":");
    const sort = p.has("sort") ? p.get("sort") : savedField;
    const order = p.has("sort") ? p.get("order") : savedOrder;
    S.sort = sort === "newest" || sort === "oldest" ? "created" : Object.hasOwn(SORTS, sort) ? sort : "default";
    S.sortOrder = order === "asc" || order === "desc" ? order : ["newest", "created", "updated"].includes(sort) ? "desc" : "asc";
    S.layout = null;
    S.layout = Object.hasOwn(LAYOUTS, p.get("layout")) ? p.get("layout") : layout();
    for (const [key, param] of Object.entries(URL_FILTERS)) S[key] = p.get(param) || "";
    if (S.type && !S.issues.some(i => i.type === S.type)) S.type = "";
    if (S.repo && !S.issues.some(i => (i.repository || "(board-wide)") === S.repo)) S.repo = "";
    if (S.epic && S.byId.get(S.epic)?.type !== "epic") S.epic = "";
    if (S.who && !["~me", "~none"].includes(S.who) && !S.issues.some(i => i.assignee === S.who)) S.who = "";
    if (!Object.hasOwn(PULSES, S.pulse)) S.pulse = "";
    const day = v => /^\d{4}-\d{2}-\d{2}$/.test(v || "") && Number.isFinite(Date.parse(v)) && new Date(v).toISOString().slice(0, 10) === v;
    const from = p.get("from"), to = p.get("to"), window = p.get("window");
    S.closedWin = window === "custom" && day(from) && day(to) && from <= to ? { from, to } : cwValid(window) ? window : null;
    S.selected = S.byId.has(p.get("issue")) ? p.get("issue") : null;
    S.showCompleted = p.get("completed") === "1";
    S.queueLimit = QUEUE_PAGE_SIZE;
    const issue = S.byId.get(S.selected);
    if (issue) { setCollapsed(issue.column, false); if (closedCat(catOf(issue.status))) S.showCompleted = true; }
    const open = issue && (layout() === "columns" || p.get("detail") === "1");
    // Popstate may leave focus in a filter; restore the URL's value rather than preserving that edit.
    if (document.activeElement instanceof HTMLElement) document.activeElement.blur();
    renderControls(); render();
    if (S.showCompleted && !issue) {
      document.querySelector('#stage .col[data-drop="done"], #completedrows')?.scrollIntoView({ block: "nearest", inline: "nearest" });
    }
    if (open) { S.opener = issue.id; select(issue.id, false); }
  } finally { restoringUrl = false; }
  syncUrl("replace");
}
window.addEventListener("popstate", () => { if (S.wf) restoreUrl(); });

// ---------- start ----------
function setFilterDisclosure(open) {
  $("secondary").hidden = !open;
  $("filtertoggle").setAttribute("aria-expanded", String(open));
}
setFilterDisclosure(false);
$("viewoptions").addEventListener("focusout", (e) => {
  if (e.relatedTarget && !$("viewoptions").contains(e.relatedTarget)) $("viewoptions").open = false;
});
$("filtertoggle").addEventListener("click", () => setFilterDisclosure($("secondary").hidden));
$("collapseempty").addEventListener("change", (e) => {
  S.collapseEmpty = e.target.checked;
  S.expandedEmpty.clear();
  try { localStorage.setItem("orbit.collapseEmpty", S.collapseEmpty ? "1" : "0"); } catch {}
  render();
});
$("sort").replaceChildren(...Object.entries(SORTS).map(([value, name]) => h("option", { value }, name)));
for (const id of ["sort", "sortorder"]) $(id).addEventListener("change", () => {
  S.sort = $("sort").value;
  S.sortOrder = $("sortorder").value;
  try { localStorage.setItem(`orbit.sort:${S.boardId}`, `${S.sort}:${S.sortOrder}`); } catch {}
  viewChanged();
});
$("clearfilters").addEventListener("click", clearFilters);
$("decks").addEventListener("change", (e) => {
  S.decks = e.target.checked;
  try { localStorage.setItem("orbit.decks", S.decks ? "1" : "0"); } catch {}
  render();
});
$("shortcuts").addEventListener("click", shortcutsDlg);
if (!TOKEN) setBanner(NO_TOKEN);
else refresh();
setInterval(poll, POLL_MS);
setInterval(() => { if (!busy()) render(); }, 30e3); // lease rings and "min left" tick between snapshot changes

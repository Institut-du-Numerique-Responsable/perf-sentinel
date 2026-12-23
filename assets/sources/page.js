// Behaviour of the sources page. Every entry and every figure panel ship in the HTML,
// open: an inline script in <head> sets html.js, under which page.css shows one panel
// at a time. This script folds the entries, drives the figure picker (a vertical tab
// list on wide screens, a labelled <select> under 720 px), and adds the search, the
// filters, the count and the template's copy button. The contents column is in toc.js. ES2018
// syntax at most: a browser that runs modules but cannot parse this file keeps
// everything open, see HEAD in scripts/build-sources.mjs.
import { initToc } from '/assets/toc.js';

const root = document.querySelector('main.sp');
const $ = (sel) => [...root.querySelectorAll(sel)];

// ---- figure picker ----
const list = root.querySelector('.fl');
const tabs = $('.fl button');
const panels = $('.panel');
const pick = document.getElementById('sp-pick');
list.setAttribute('role', 'tablist');
list.setAttribute('aria-orientation', 'vertical');
for (const b of tabs) {
  b.setAttribute('role', 'tab');
  b.setAttribute('aria-controls', b.dataset.p);
}
for (const p of panels) {
  p.setAttribute('role', 'tabpanel');
  p.setAttribute('aria-labelledby', `tab-${p.id}`);
}

function select(id) {
  pick.value = id;
  for (const b of tabs) {
    const on = b.dataset.p === id;
    b.setAttribute('aria-selected', String(on));
    b.tabIndex = on ? 0 : -1;
  }
  for (const p of panels) p.classList.toggle('on', p.id === id);
}
// A figure picked from a link or the <select> shows its button in the list, which scrolls on its own.
function inList(id) {
  const b = tabs.find((t) => t.dataset.p === id);
  const l = list.getBoundingClientRect();
  const r = b.getBoundingClientRect();
  if (l.height && (r.top < l.top || r.bottom > l.bottom)) list.scrollTop += r.top - l.top - 36; // room for its group label
}
const keep = (id) => history.replaceState(null, '', `#${id}`);
// A panel taller than the screen: its top comes back into view, the list stays where it is.
function reveal(id) {
  const p = document.getElementById(id);
  if (p.getBoundingClientRect().top < 0) p.scrollIntoView();
}
for (const b of tabs) b.addEventListener('click', () => { select(b.dataset.p); keep(b.dataset.p); reveal(b.dataset.p); });
pick.addEventListener('change', () => { select(pick.value); keep(pick.value); inList(pick.value); });
list.addEventListener('keydown', (e) => {
  const i = tabs.indexOf(document.activeElement);
  if (i < 0) return;
  const j = { ArrowDown: i + 1, ArrowUp: i - 1, Home: 0, End: tabs.length - 1 }[e.key];
  if (j === undefined || j < 0 || j >= tabs.length) return;
  e.preventDefault();
  tabs[j].focus();
  tabs[j].click();
});

// ---- entries, search and filters ----
const entries = $('details.e');
for (const d of entries) d.open = false;
const doms = $('.dom');
const q = document.getElementById('sp-q');
const chips = $('.chip');
const count = document.getElementById('sp-count');
const none = document.getElementById('sp-none');
// Accents and case aside: « schone » finds Schöne.
const fold = (s) => s.normalize('NFD').replace(/[̀-ͯ]/g, '').toLowerCase();
const text = new Map(entries.map((d) => [d, fold(d.textContent)]));

function filter() {
  const s = fold(q.value.trim());
  const on = { d: [], r: [], g: [] };
  for (const c of chips) if (c.getAttribute('aria-pressed') === 'true') on[c.dataset.f].push(c.dataset.v);
  const active = s || on.d.length || on.r.length || on.g.length;
  let n = 0;
  for (const d of entries) {
    const ok = text.get(d).includes(s) && ['d', 'r', 'g'].every((f) => !on[f].length || on[f].includes(d.dataset[f]));
    d.hidden = !ok;
    n += ok;
  }
  // A domain shows while it has an entry left; an empty domain only when nothing filters.
  for (const dom of doms) {
    dom.hidden = dom.querySelector('details.e') ? !dom.querySelector('details.e:not([hidden])') : Boolean(active);
  }
  none.hidden = n > 0;
  // Written only when it changes: the live region then speaks after a search or a filter, not on load.
  const said = (n < 2 ? count.dataset.one : count.dataset.text).replace('{n}', n).replace('{total}', entries.length);
  if (count.textContent !== said) count.textContent = said;
}
let typing;
q.addEventListener('input', () => { clearTimeout(typing); typing = setTimeout(filter, 120); });
for (const c of chips) {
  c.addEventListener('click', () => {
    c.setAttribute('aria-pressed', String(c.getAttribute('aria-pressed') !== 'true'));
    filter();
  });
}
function clear() {
  q.value = '';
  for (const c of chips) c.setAttribute('aria-pressed', 'false');
  filter();
}
document.getElementById('sp-clear').addEventListener('click', () => { clear(); q.focus(); });
document.addEventListener('keydown', (e) => {
  if (e.key === '/' && !e.target.closest('input,select,textarea')) { e.preventDefault(); q.focus(); }
});

// ---- hash: a figure selects its panel, an entry opens (filters cleared when they hide it) ----
// A malformed escape (#%) is kept as typed instead of throwing.
function hashId() {
  try { return decodeURIComponent(location.hash.slice(1)); } catch { return location.hash.slice(1); }
}
function route() {
  const id = hashId();
  const el = id && document.getElementById(id);
  if (!el) return;
  // A figure's panel, or one of the aliases inside it (one per constant of the row).
  const panel = el.closest('.panel');
  const entry = el.closest('details.e'); // an entry, or an old id kept inside it
  if (panel) {
    select(panel.id);
    panel.scrollIntoView();
    inList(panel.id);
  } else if (entry) {
    if (entry.hidden) clear();
    entry.open = true;
    entry.scrollIntoView();
  }
}
addEventListener('hashchange', route);
// A link to the hash already in the address bar fires no hashchange: route it anyway.
root.addEventListener('click', (e) => {
  const a = e.target.closest('a[href^="#"]');
  if (a && a.getAttribute('href') === '#' + hashId()) route();
});

// ---- contents column and back to top ----
initToc(root);

// ---- copy the entry template ----
const copyBtn = document.getElementById('tpl-copy');
if (copyBtn) {
  const msg = document.getElementById('tpl-msg');
  const label = copyBtn.querySelector('span');
  const idle = label.textContent;
  let reset;
  copyBtn.hidden = false;
  copyBtn.addEventListener('click', async () => {
    let ok = true;
    try { await navigator.clipboard.writeText(root.querySelector('.tplf pre').textContent); } catch { ok = false; }
    // Emptied first, so that a second copy is announced again.
    msg.textContent = '';
    setTimeout(() => { msg.textContent = ok ? copyBtn.dataset.done : copyBtn.dataset.fail; }, 50);
    if (!ok) { getSelection().selectAllChildren(root.querySelector('.tplf pre')); return; }
    copyBtn.dataset.state = 'done';
    label.textContent = copyBtn.dataset.copied;
    clearTimeout(reset);
    reset = setTimeout(() => { delete copyBtn.dataset.state; label.textContent = idle; }, 2000);
  });
}

select(tabs[0].dataset.p);
filter();
route();
document.documentElement.dataset.spReady = '1';

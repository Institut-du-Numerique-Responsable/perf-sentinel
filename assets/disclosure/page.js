// The /disclosure page: one sheet of the report at a time, a frame on the part explained, and the
// text of the reader's own route. The texts live in the page (#texts), so it reads without this.
const PROFILES = ['rse', 'tech', 'legal'];
const FROM_SITE = { exec: 'rse', proc: 'legal' }; // the site's other two profiles read the closest route
const root = document.documentElement;
const $ = (q, from = document) => from.querySelector(q);
const $$ = (q, from = document) => [...from.querySelectorAll(q)];
const tour = $('#tour'), view = $('#view'), say = $('#say'), map = $('#map'), fake = $('#fake');
const sheets = $$('.pg'), zones = $$('.z');
const sheetOf = (id) => sheets.indexOf($(`.z[data-zone="${id}"]`).closest('.pg'));
const order = zones.map((z) => z.dataset.zone);
const routes = Object.fromEntries(PROFILES.map((p) => [p, new Map($$(`#texts [data-profile="${p}"] article`).map((a) => [a.dataset.step, a]))]));

const known = (v) => (PROFILES.includes(v) ? v : Object.hasOwn(FROM_SITE, v ?? '') && FROM_SITE[v]);
function firstProfile() {
  const asked = known(new URLSearchParams(location.search).get('profile'));
  if (asked) return asked;
  try { return known(localStorage.getItem('ps-persona')) || 'tech'; } catch { return 'tech'; }
}
// The nearest step of a route, on the same sheet when there is one.
function near(profile, id) {
  const ids = [...routes[profile].keys()];
  if (!order.includes(id) || ids.includes(id)) return ids.includes(id) ? id : ids[0];
  const away = (x) => Math.abs(order.indexOf(x) - order.indexOf(id)) + (sheetOf(x) === sheetOf(id) ? 0 : order.length);
  return ids.reduce((a, b) => (away(b) < away(a) ? b : a));
}
let profile = firstProfile();
let step = near(profile, location.hash.slice(1));
let whole = false, altered = false;

for (const z of zones) {
  const pin = document.createElement('button');
  pin.type = 'button';
  pin.className = 'pin';
  pin.dataset.go = z.dataset.zone;
  ($('tr:first-child > :last-child', z.matches('tbody') ? z : document.createElement('i')) || z).append(pin);
}

function camera() {
  const small = matchMedia('(max-width:820px)').matches;
  const vw = view.clientWidth, vh = view.clientHeight;
  view.style.setProperty('--vw', `${vw}px`);
  const sheet = sheets[sheetOf(step)], zone = $(`.z[data-zone="${step}"]`), spot = $('.spot', sheet);
  const s = sheet.getBoundingClientRect(), r = zone.getBoundingClientRect(), now = s.width / sheet.offsetWidth || 1;
  const x = (r.left - s.left) / now, y = (r.top - s.top) / now, w = r.width / now, h = r.height / now, m = small ? 6 : 9;
  spot.style.width = `${w + 2 * m}px`;
  spot.style.height = `${h + 2 * m}px`;
  spot.style.transform = `translate(${x - m}px,${y - m}px)`;
  const W = sheet.offsetWidth, H = sheet.offsetHeight;
  let k = 1;
  if (whole) k = Math.min((vw - 24) / W, (vh - 24) / H);
  else if (!small) k = Math.max(Math.min(1.35, vw / (w + 116), (vh - 40) / (h + 36)), Math.min(0.8, vw / W));
  const tx = W * k <= vw ? (vw - W * k) / 2 : Math.min(0, Math.max(vw - W * k, vw / 2 - (x + w / 2) * k));
  const aim = h * k > vh - 30 ? 18 - y * k : vh / 2 - (y + h / 2) * k;
  const ty = H * k <= vh ? (vh - H * k) / 2 : Math.min(12, Math.max(vh - H * k - 12, aim));
  sheet.style.transform = `translate(${tx}px,${ty}px) scale(${k})`;
}

function forge() {
  const d = fake.dataset;
  fake.classList.toggle('bad', altered);
  $('#alter').textContent = altered ? d.restore : d.alter;
  $('#again').textContent = altered ? d.false : d.real;
  $('#verdict').textContent = altered ? d.differ : d.same;
}

function draw() {
  const held = tour.contains(document.activeElement) && document.activeElement;
  const ids = [...routes[profile].keys()], at = ids.indexOf(step), text = routes[profile].get(step), here = sheetOf(step), d = tour.dataset;
  sheets.forEach((s, i) => { s.classList.toggle('on', i === here); s.inert = i !== here; });
  zones.forEach((z) => { z.classList.toggle('on', z.dataset.zone === step); z.classList.toggle('off', !ids.includes(z.dataset.zone)); });
  for (const pin of $$('.pin')) {
    const n = ids.indexOf(pin.dataset.go);
    pin.hidden = n < 0;
    pin.textContent = n + 1;
    if (n >= 0) pin.setAttribute('aria-label', `${d.pageLabel} ${n + 1}, ${$('h3', routes[profile].get(ids[n])).textContent}`);
    if (n === at) pin.setAttribute('aria-current', 'step'); else pin.removeAttribute('aria-current');
  }
  $$('.thumbs button').forEach((b, i) => { b.hidden = !ids.some((id) => sheetOf(id) === i); b.setAttribute('aria-pressed', i === here); });
  $$('.seg button').forEach((b) => b.setAttribute('aria-pressed', b.dataset.p === profile));
  const parts = [...text.children].map((e) => e.cloneNode(true));
  say.replaceChildren(...parts.filter((e) => !e.matches('.box')));
  $('#write').replaceChildren(...parts.filter((e) => e.matches('.box')));
  $('.body').scrollTop = 0;
  const lit = text.dataset.map.split(' ').filter(Boolean);
  map.hidden = !lit.length;
  $$('[data-m]', map).forEach((e) => e.classList.toggle('on', lit.includes(e.dataset.m)));
  map.setAttribute('aria-label', `${d.map} ${$$('.on', map).map((e) => e.textContent).join(', ')}`);
  fake.hidden = step !== 'check';
  altered = false;
  forge();
  view.classList.toggle('all', whole);
  $('#whole').textContent = whole ? d.detail : d.whole;
  $('#count').textContent = `${at + 1} ${d.of} ${ids.length}`;
  $('#prev').disabled = !at;
  $('#next').textContent = at === ids.length - 1 ? d.again : d.next;
  $$('#texts > section').forEach((s) => s.classList.toggle('on', s.dataset.profile === profile));
  camera();
  // The control that had the focus may be on a hidden sheet or off by now: the text takes over.
  if (held && (held.disabled || held.hidden || held.closest('[inert]'))) $('.body').focus({ preventScroll: true });
  // The address shares this step for this reader. The profile stored for the site stays as it was.
  const query = new URLSearchParams(location.search);
  query.set('profile', profile);
  const where = `?${query}#${step}`;
  history.replaceState(null, '', where);
  const other = $('[data-lang-switch]');
  if (other) other.href = other.pathname + where;
}
function go(id) { step = id; whole = false; draw(); }
function move(by) { const ids = [...routes[profile].keys()]; go(ids[(ids.indexOf(step) + by + ids.length) % ids.length]); }

tour.addEventListener('click', (e) => {
  const b = e.target.closest('button'), z = e.target.closest('.z');
  if (b?.dataset.go) go(b.dataset.go);
  else if (b?.dataset.p) { profile = b.dataset.p; step = near(profile, step); draw(); }
  else if (b?.dataset.page) go([...routes[profile].keys()].find((id) => sheetOf(id) === Number(b.dataset.page)));
  else if (b?.id === 'prev') move(-1);
  else if (b?.id === 'next') move(1);
  else if (b?.id === 'whole') { whole = !whole; draw(); }
  else if (b?.id === 'alter') { altered = !altered; forge(); }
  else if (z && !z.matches('.off') && !String(getSelection())) go(z.dataset.zone);
});
addEventListener('keydown', (e) => {
  if (e.altKey || e.ctrlKey || e.metaKey || e.shiftKey || !(e.target === document.body || tour.contains(e.target))) return;
  const ids = [...routes[profile].keys()], at = ids.indexOf(step);
  if (e.key === 'ArrowRight' && at < ids.length - 1) move(1);
  if (e.key === 'ArrowLeft' && at) move(-1);
});
addEventListener('hashchange', () => { step = near(profile, location.hash.slice(1)); draw(); });
draw();
new ResizeObserver(camera).observe(view);
sheets.forEach((s) => new ResizeObserver(camera).observe(s));
document.fonts?.ready.then(camera);
root.dataset.spReady = '1';

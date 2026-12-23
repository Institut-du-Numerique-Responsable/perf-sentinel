// The contents column shared by the sources, comparison and performance pages: open on wide
// screens and folded under the intro on narrow ones, the current section marked, and the
// back-to-top button. ES2018 syntax at most, like the page scripts that import it.
const LINE = 130; // px under the top of the window: a section is current once its top has passed it
const SPAN = 90; // px of scroll every entry stays current for, at least, at the end of the page

export function initToc(root) {
  const toc = root.querySelector('#toc');
  const wide = matchMedia('(min-width:1200px)');
  const fit = () => { toc.open = wide.matches; };
  wide.addEventListener('change', fit);
  fit();

  const spy = [...toc.querySelectorAll('nav a')].map((a) => [a, document.getElementById(a.getAttribute('href').slice(1))]).filter(([, el]) => el);
  let picked = null; // a clicked entry stays current until the reader scrolls
  // In a tall window the page ends before the last headings reach LINE: those share what is
  // left of the scroll, in order, so none of them is ever skipped.
  function current() {
    if (picked) return picked;
    const seen = spy.filter(([, el]) => !el.hidden);
    const end = document.documentElement.scrollHeight - innerHeight - 2;
    const at = seen.map(([, el]) => el.getBoundingClientRect().top + scrollY - LINE);
    let near = at.filter((y) => y < end).length;
    const from = () => (near ? Math.max(0, at[near - 1]) : 0);
    while (near && near < seen.length && (end - from()) / (seen.length - near) < SPAN) near--;
    let cur = null;
    seen.forEach(([a], i) => {
      const start = i < near ? at[i] : Math.min(at[i], from() + (end - from()) * (i - near + 1) / (seen.length - near));
      if (scrollY >= start) cur = a;
    });
    return cur;
  }
  function mark() {
    const cur = current();
    for (const [a] of spy) {
      if (a === cur) a.setAttribute('aria-current', 'location');
      else a.removeAttribute('aria-current');
      a.parentElement.classList.toggle('in', Boolean(cur) && a !== cur && a.parentElement.contains(cur));
    }
  }
  let due = 0;
  const later = () => { if (!due) due = requestAnimationFrame(() => { due = 0; mark(); }); };
  addEventListener('scroll', later, { passive: true });
  addEventListener('resize', later);
  new ResizeObserver(later).observe(root); // a fold or a filter moves the sections without a scroll
  for (const type of ['wheel', 'touchmove', 'keydown', 'pointerdown']) addEventListener(type, () => { picked = null; }, { passive: true });
  toc.addEventListener('click', (e) => {
    const a = e.target.closest('nav a');
    if (a) { picked = a; mark(); }
  });
  mark();

  // Back to top, on narrow screens once the contents block has left the screen.
  const up = root.querySelector('.totop');
  new IntersectionObserver(([e]) => up.classList.toggle('on', !e.isIntersecting && e.boundingClientRect.top < 0)).observe(toc);
}

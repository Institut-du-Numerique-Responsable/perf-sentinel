// The comparison and performance pages: the contents column, and a solution's entry that opens
// when the address names it.
import { initToc } from '/assets/toc.js';

initToc(document.querySelector('main.sp'));

function route() {
  let id = location.hash.slice(1);
  try { id = decodeURIComponent(id); } catch { /* a malformed escape stays as typed */ }
  const entry = id && document.getElementById(id);
  if (entry && entry.matches('details.sol')) {
    entry.open = true;
    entry.scrollIntoView();
  }
}
addEventListener('hashchange', route);
route();
document.documentElement.dataset.spReady = '1';

// What the comparison and performance pages share: their page shell, sections, contents
// column and typography. Both reuse the stylesheet of the sources page and add
// assets/evaluation/page.css. Every text is written once per language, side by side.
import { mkdirSync, renameSync, writeFileSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';
import { page } from './site-chrome.mjs';

export const SITE = join(dirname(fileURLToPath(import.meta.url)), '..');
export const LANGS = ['en', 'fr'];
const ORIGIN = 'https://perf-sentinel.dev';
const EXT = '<span data-arrow="ext" aria-hidden="true"> ↗</span>';
export const CHEVRON = '<svg class="chev" viewBox="0 0 16 16" aria-hidden="true"><path d="M6 3.5l4.5 4.5L6 12.5"/></svg>';
const UP = '<svg viewBox="0 0 16 16" aria-hidden="true"><path d="M8 13V3.5M3.8 7.5L8 3.3l4.2 4.2"/></svg>';

/** A link: to another site it opens a tab and carries the arrow, within the site it does neither. */
export const link = (href, text) => href.startsWith('https:')
  ? `<a href="${href}" target="_blank" rel="noopener">${text}${EXT}</a>` : `<a href="${href}">${text}</a>`;

/** French spacing on the text between tags: no line starts with « : » or splits a number from its unit. */
export const nbsp = (html) => html.replace(/>([^<]+)</g, (_, t) => `>${t
  .replace(/ ([:;?!%»↗])/g, '\u00a0$1').replace(/« /g, '«\u00a0')
  .replace(/(\d) (?=\d{3}(?!\d))/g, '$1\u202f')
  .replace(/(\d) (?=(?:Go|Mo|Ko|s|µs|M\/s|k\/s|millions?)(?![\p{L}\d]))/gu, '$1\u00a0')}<`);

const head = (title, body) => `<div class="hd">${title}<div class="hb">${body}</div></div>`;
const paras = (list) => list.map((p) => `<p>${p}</p>`).join('');

export const intro = (h1, paragraphs) => `<section class="intro">${head(`<h1 id="top-title">${h1}</h1>`, paras(paragraphs))}</section>`;
/** lead: paragraphs, or markup when the section needs more than text beside its title. */
export const section = (id, title, lead, body = '') =>
  `<section class="sec" id="${id}">${head(`<h2>${title}</h2>`, Array.isArray(lead) ? paras(lead) : lead)}${body}</section>`;

// Same drawings as the technologies page: a full, half or empty disc in front of the word.
const SIGN = {
  full: '<circle cx="8" cy="8" r="6.2" fill="currentColor"/>',
  half: '<circle cx="8" cy="8" r="6.2"/><path d="M8 1.8a6.2 6.2 0 0 0 0 12.4z" fill="currentColor"/>',
  none: '<circle cx="8" cy="8" r="6.2"/>',
};
export const sign = (verdict) => {
  if (!SIGN[verdict]) throw new Error(`unknown verdict "${verdict}"`);
  return `<svg viewBox="0 0 16 16" aria-hidden="true">${SIGN[verdict]}</svg>`;
};

/** rows: [name, first cell, second cell, verdict, text of the verdict]; heads: the three columns after the name. */
export const verdictTable = (id, label, name, heads, rows) =>
  `<div class="mw" tabindex="0" role="region" aria-label="${label}"><table class="mx" id="${id}"><thead><tr><th scope="col">${name}</th>${heads.map((h) => `<th scope="col">${h}</th>`).join('')}</tr></thead><tbody>` +
  rows.map(([row, a, b, v, text]) => `<tr><th scope="row">${row}</th><td data-l="${heads[0]}">${a}</td><td data-l="${heads[1]}">${b}</td><td class="${v}" data-l="${heads[2]}"><span class="c">${sign(v)}<span>${text}</span></span></td></tr>`).join('') + '</tbody></table></div>';

/** items: [id, label, sub items]. It ships open: without JavaScript it is a plain list of links. */
export function contents(lang, items) {
  const label = lang === 'fr' ? 'Sur cette page' : 'On this page';
  const li = ([id, text, sub]) => `<li><a href="#${id}">${text}</a>${sub ? `<ol>${sub.map(li).join('')}</ol>` : ''}</li>`;
  return `<details class="toc" id="toc" open><summary>${CHEVRON}${label}</summary><nav aria-label="${label}"><ol>${items.map(li).join('')}</ol></nav></details>`;
}

const FORBIDDEN = /maison|home-?grown|home-?made|mes essais|my tests|\b17\s?(?:Mo|MB)|\b190\s?(?:Mo|MB)|—|undefined|\bNaN\b/i;

/** Builds slug for both languages and writes nothing unless both are complete. copy: {en, fr} of {title, desc}.
    extraHead: the stylesheet and script a page adds to the shared ones. */
export function writePages(slug, copy, main, outDir = SITE, extraHead = '') {
  const path = { en: `/${slug}`, fr: `/fr/${slug}` };
  const alternates = `<link rel="alternate" hreflang="en" href="${ORIGIN}${path.en}"><link rel="alternate" hreflang="fr" href="${ORIGIN}${path.fr}"><link rel="alternate" hreflang="x-default" href="${ORIGIN}${path.en}">`;
  // The js class lands before the body paints and goes on load unless page.js set spReady, as on the sources page.
  const assets = '<link rel="stylesheet" href="/assets/sources/page.css"><link rel="stylesheet" href="/assets/evaluation/page.css"><script>(function(h){h.classList.add(\'js\');addEventListener(\'load\',function(){if(!h.dataset.spReady)h.classList.remove(\'js\')})})(document.documentElement)</script>';
  // The English page follows the stored choice, else the browser language; the French one never redirects.
  const redirect = `<script>(function(){var l=null;try{l=localStorage.getItem('ps-lang')}catch(e){}if(l!=='fr'&&l!=='en')l=(navigator.language||'').toLowerCase().indexOf('fr')===0?'fr':'en';if(l==='fr')location.replace('${path.fr}'+location.hash);})();</script>`;
  const pages = LANGS.map((lang) => {
    const top = lang === 'fr' ? 'Retour en haut' : 'Back to top';
    let html = main(lang) + `<a class="totop" href="#top-title" data-plain>${UP}<span class="sr">${top}</span></a><script type="module" src="/assets/evaluation/page.js"></script>`;
    const bad = html.replace(/<[^>]+>/g, ' ').match(FORBIDDEN);
    if (bad) throw new Error(`${path[lang]}: "${bad[0]}" must not appear on the page`);
    if (lang === 'fr') html = nbsp(html);
    const other = lang === 'fr' ? 'en' : 'fr';
    return [lang === 'fr' ? `fr/${slug}.html` : `${slug}.html`, page(lang, path[other], copy[lang].title, copy[lang].desc, html,
      { head: `<link rel="canonical" href="${ORIGIN}${path[lang]}">${alternates}${assets}${extraHead}${lang === 'en' ? redirect : ''}`, mainClass: 'sp' })];
  });
  mkdirSync(join(outDir, 'fr'), { recursive: true });
  for (const [file, html] of pages) {
    writeFileSync(join(outDir, `${file}.tmp`), html);
    renameSync(join(outDir, `${file}.tmp`), join(outDir, file));
  }
}

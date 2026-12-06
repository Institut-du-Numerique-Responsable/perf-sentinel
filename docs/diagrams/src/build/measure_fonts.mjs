// Measure the advance width (in em) of every character the diagram labels use,
// in the four embedded faces, and write metrics.json. lib.py places code chips
// with it. Run again only when fonts.css or the label character set changes:
//   node docs/diagrams/src/build/measure_fonts.mjs <path to a @playwright/test install>
// (for example crates/sentinel-cli/tests/browser after `npm install` there).
import { createRequire } from 'module';
import fs from 'fs';
import path from 'path';
import { fileURLToPath } from 'url';

const here = path.dirname(fileURLToPath(import.meta.url));
const root = path.resolve(here, '../../../..');
const require = createRequire(path.resolve(process.argv[2], 'package.json'));
const { chromium } = require('@playwright/test');

const css = fs.readFileSync(path.join(root, 'crates/sentinel-core/src/report/html/fonts.css'), 'utf8');
// Printable ASCII, Latin-1 and every character of the drawing modules.
const chars = new Set();
for (let c = 0x20; c < 0x7f; c++) chars.add(String.fromCodePoint(c));
for (let c = 0xa0; c <= 0xff; c++) chars.add(String.fromCodePoint(c));
for (const f of fs.readdirSync(here).filter((n) => n.endsWith('.py'))) {
  for (const ch of fs.readFileSync(path.join(here, f), 'utf8')) if (ch >= ' ') chars.add(ch);
}
const faces = [['DM Sans', 400], ['DM Sans', 600], ['JetBrains Mono', 400], ['JetBrains Mono', 500]];

const browser = await chromium.launch({ channel: 'chrome' });
const page = await browser.newPage();
await page.setContent(`<style>${css}</style>`);
const table = await page.evaluate(async ({ faces, chars }) => {
  for (const [fam, w] of faces) await document.fonts.load(`${w} 100px '${fam}'`);
  const ctx = document.createElement('canvas').getContext('2d');
  const out = {};
  for (const [fam, w] of faces) {
    ctx.font = `${w} 1000px '${fam}'`;
    const row = {};
    for (const ch of [...chars].sort()) row[ch] = Math.round(ctx.measureText(ch).width) / 1000;
    out[`${fam}|${w}`] = row;
  }
  // Ink extent of the code chips' face over printable ASCII (code spans are
  // never translated), in em: lib.py sizes the chip box on the whole range
  // and centres a line's chip text on the extents of its own glyphs.
  ctx.font = "400 1000px 'JetBrains Mono'";
  let ascent = 0, descent = 0;
  const glyphs = {};
  for (let c = 0x21; c < 0x7f; c++) {
    const ch = String.fromCodePoint(c);
    const m = ctx.measureText(ch);
    ascent = Math.max(ascent, m.actualBoundingBoxAscent);
    descent = Math.max(descent, m.actualBoundingBoxDescent);
    glyphs[ch] = [Math.round(m.actualBoundingBoxAscent) / 1000, Math.round(m.actualBoundingBoxDescent) / 1000];
  }
  out['JetBrains Mono|400|ink'] = {
    ascent: Math.round(ascent) / 1000, descent: Math.round(descent) / 1000, glyphs,
  };
  return out;
}, { faces, chars: [...chars] });
await browser.close();
fs.writeFileSync(path.join(here, 'metrics.json'), JSON.stringify(table, null, 0) + '\n');
console.log(`metrics.json: ${faces.length} faces, ${chars.size} characters, chip ink extent`);

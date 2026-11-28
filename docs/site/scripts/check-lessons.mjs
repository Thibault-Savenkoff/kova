// Runs every lesson's solution through the real compiler (the same WebAssembly the page uses) and
// checks it prints what the lesson expects. A starter must not already pass.
import { readFileSync } from 'node:fs';
import { flat } from '../src/learn/lessons.js';
import { verify } from '../src/learn/checks.js';

const bytes = readFileSync(new URL('../public/learn/kova.wasm', import.meta.url));
const imports = { env: { kova_now: () => Date.now() / 1000, kova_pause: () => {} } };

async function run(source, french = 0) {
  const { instance } = await WebAssembly.instantiate(bytes, imports);
  const x = instance.exports;
  const enc = new TextEncoder().encode(source);
  const p = x.kova_alloc(enc.length);
  new Uint8Array(x.memory.buffer, p, enc.length).set(enc);
  const r = x.kova_eval(p, enc.length, french, 1);
  const len = new DataView(x.memory.buffer).getUint32(r, true);
  return JSON.parse(new TextDecoder().decode(new Uint8Array(x.memory.buffer, r + 4, len)));
}

let bad = 0;
let failures = 0;
const pick = (x, lang) => (typeof x === 'string' ? x : x[lang]);
for (const l of flat) {
  for (const french of [0, 1]) {
    const lang = french ? 'fr' : 'en';
    const a = await run(pick(l.solution, lang), french);
    const out = a.out.replace(/\n$/, '');
    if (!a.ok || out !== pick(l.expect, lang)) {
      bad++;
      console.error(`✗ ${l.id} (${lang}): expected ${JSON.stringify(pick(l.expect, lang))}, got ${JSON.stringify(out)} ${a.err}`);
    }
  }
  // Extra checks: the solution passes all of them, and at least one changes the output.
  for (const french of [0, 1]) {
    const lang = french ? 'fr' : 'en';
    const solution = pick(l.solution, lang);
    const again = (source, { french }) => run(source, french ? 1 : 0);
    const bad = await verify(l, solution, solution, again, !!french, (x) => pick(x, lang));
    if (bad) {
      failures++;
      console.error(`✗ ${l.id} (${lang}): the solution fails its own check ${JSON.stringify(bad)}`);
    }
    let moves = (l.checks ?? []).length === 0;
    for (const swaps of l.checks ?? []) {
      let changed = solution;
      for (const [from, to] of swaps) changed = changed.replace(from, () => to);
      if ((await run(changed, french)).out.replace(/\n$/, '') !== pick(l.expect, lang)) moves = true;
    }
    if (!moves) {
      failures++;
      console.error(`✗ ${l.id} (${lang}): no check changes the output, so a plain print would pass`);
    }
  }
  for (const lang of ['en', 'fr']) {
    const starter = typeof l.starter === 'string' ? l.starter : l.starter[lang];
    const s = await run(starter, lang === 'fr' ? 1 : 0);
    if (s.ok && s.out.replace(/\n$/, '') === pick(l.expect, lang)) {
      bad++;
      console.error(`✗ ${l.id} (${lang}): the starter already passes`);
    }
  }
}
if (bad || failures) process.exit(1);
console.log(`✓ ${flat.length} lessons: every solution prints what it should`);

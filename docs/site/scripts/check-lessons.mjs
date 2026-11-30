// Runs every lesson's solution through the real compiler (the same WebAssembly the page uses) and
// checks it prints what the lesson expects. A starter must not already pass.
import { readFileSync } from 'node:fs';
import { flat } from '../src/learn/lessons.js';
import { verify } from '../src/learn/checks.js';

const bytes = readFileSync(new URL('../public/learn/kova.wasm', import.meta.url));
const imports = { env: { kova_now: () => Date.now() / 1000, kova_pause: () => {} } };

async function run(source, french = 0, world = undefined) {
  const { instance } = await WebAssembly.instantiate(bytes, imports);
  const x = instance.exports;
  if (world) {
    const w = new TextEncoder().encode(JSON.stringify(world));
    const q = x.kova_alloc(w.length);
    new Uint8Array(x.memory.buffer, q, w.length).set(w);
    x.kova_world(q, w.length);
  }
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
// Does a run do what the lesson wants: print `expect`, or print it and stop with the `stops` error?
const passes = (l, lang, r) => {
  const out = r.out.replace(/\n$/, '');
  return l.stops ? !r.ok && (r.err ?? '').includes(pick(l.stops, lang)) && out === pick(l.expect ?? '', lang) : r.ok && out === pick(l.expect, lang);
};
const worldOf = (l, lang) => (l.world ? ('en' in l.world ? l.world[lang] : l.world) : undefined);
for (const l of flat) {
  for (const french of [0, 1]) {
    const lang = french ? 'fr' : 'en';
    const a = await run(pick(l.solution, lang), french, worldOf(l, lang));
    const out = a.out.replace(/\n$/, '');
    // `stops`: the solution must print `expect`, then stop with an error containing that text.
    if (!passes(l, lang, a)) {
      bad++;
      console.error(`✗ ${l.id} (${lang}): expected ${JSON.stringify(pick(l.expect, lang))}, got ${JSON.stringify(out)} ${a.err}`);
    }
  }
  // Extra checks: the solution passes all of them, and at least one changes the output.
  for (const french of [0, 1]) {
    const lang = french ? 'fr' : 'en';
    const solution = pick(l.solution, lang);
    const again = (source, { french }) => run(source, french ? 1 : 0, worldOf(l, lang));
    const bad = await verify(l, solution, solution, again, !!french, (x) => pick(x, lang));
    if (bad) {
      failures++;
      console.error(`✗ ${l.id} (${lang}): the solution fails its own check ${JSON.stringify(bad)}`);
    }
    let moves = (l.checks ?? []).length === 0;
    for (const swaps of l.checks ?? []) {
      let changed = solution;
      for (const [from, to] of swaps) changed = changed.replace(from, () => to);
      if (!passes(l, lang, await run(changed, french, worldOf(l, lang)))) moves = true;
    }
    if (!moves) {
      failures++;
      console.error(`✗ ${l.id} (${lang}): no check changes the output, so a plain print would pass`);
    }
  }
  for (const lang of ['en', 'fr']) {
    const starter = typeof l.starter === 'string' ? l.starter : l.starter[lang];
    const s = await run(starter, lang === 'fr' ? 1 : 0, worldOf(l, lang));
    if (passes(l, lang, s)) {
      bad++;
      console.error(`✗ ${l.id} (${lang}): the starter already passes`);
    }
  }
}
if (bad || failures) process.exit(1);
console.log(`✓ ${flat.length} lessons: every solution prints what it should`);

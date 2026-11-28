// Runs every lesson's solution through the real compiler (the same WebAssembly the page uses) and
// checks it prints what the lesson expects. A starter must not already pass.
import { readFileSync } from 'node:fs';
import { flat } from '../src/learn/lessons.js';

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
  for (const lang of ['en', 'fr']) {
    const starter = typeof l.starter === 'string' ? l.starter : l.starter[lang];
    const s = await run(starter, lang === 'fr' ? 1 : 0);
    if (s.ok && s.out.replace(/\n$/, '') === pick(l.expect, lang)) {
      bad++;
      console.error(`✗ ${l.id} (${lang}): the starter already passes`);
    }
  }
}
if (bad) process.exit(1);
console.log(`✓ ${flat.length} lessons: every solution prints what it should`);

// Checks an exercise beyond its one expected output, so that `print("B")` does not pass for a `match`.
//  - `lesson.checks`: lists of text swaps `[from, to]`. The learner's code and the solution are both
//    changed the same way and run again: the outputs must be the same.
//  - `lesson.needs`: `{ re, say }`, something the code must contain (a calculation, a `%`).
// Returns null when everything holds, else what is wrong.

// The learner may space a line otherwise (`let x : Int`): only the words and signs must be there.
const spaced = (text) =>
  new RegExp(
    (text.match(/"[^"]*"|\w+|\S/g) ?? []).map((t) => t.replace(/[.*+?^${}()|[\]\\]/g, '\\$&')).join('\\s*'),
  );

export async function verify(lesson, code, solution, run, french, pick) {
  for (const n of lesson.needs ?? []) {
    if (!new RegExp(n.re).test(code)) return { kind: 'need', say: pick(n.say) };
  }
  for (const swaps of lesson.checks ?? []) {
    let mine = code;
    let reference = solution;
    for (const [from, to] of swaps) {
      const found = spaced(from);
      if (!found.test(mine)) return { kind: 'keep', line: from };
      mine = mine.replace(found, () => to);
      reference = reference.replace(from, () => to);
    }
    const [a, b] = [await run(mine, { french }), await run(reference, { french })];
    // A program that must stop: its printed text and its error together.
    const shape = (r) => (lesson.stops ? r.out.replace(/\n$/, '') + '\u0000' + (r.err ?? '').split('\n')[0] : r.ok ? r.out.replace(/\n$/, '') : null);
    const want = shape(b);
    const got = shape(a);
    if (got !== want) return { kind: 'differs', change: swaps.map(([f, t]) => `${f} → ${t}`).join(', '), want, got };
  }
  return null;
}

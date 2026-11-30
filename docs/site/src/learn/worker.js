// Runs Kova programs off the page's thread: the page can stop this worker whenever a program loops forever.
let module = null;

const imports = {
  env: {
    kova_now: () => Date.now() / 1000,
    // `system.sleep`: this thread has nothing else to do, so it waits.
    kova_pause: (seconds) => {
      const end = Date.now() + seconds * 1000;
      while (Date.now() < end);
    },
  },
};

self.onmessage = async ({ data: { id, wasm, source, french, run, world } }) => {
  try {
    module ??= await WebAssembly.compile(await (await fetch(wasm)).arrayBuffer());
    // A new instance for each run: whatever a program leaves behind (or breaks) is gone.
    const { exports: x } = await WebAssembly.instantiate(module, imports);
    // The files and the keyboard of the program (a browser has none): a world made up by the lesson.
    if (world) {
      const w = new TextEncoder().encode(JSON.stringify(world));
      const at = x.kova_alloc(w.length);
      new Uint8Array(x.memory.buffer, at, w.length).set(w);
      x.kova_world(at, w.length);
    }
    const bytes = new TextEncoder().encode(source);
    const at = x.kova_alloc(bytes.length);
    new Uint8Array(x.memory.buffer, at, bytes.length).set(bytes);
    const answer = x.kova_eval(at, bytes.length, french ? 1 : 0, run ? 1 : 0);
    const length = new DataView(x.memory.buffer).getUint32(answer, true);
    const text = new TextDecoder().decode(new Uint8Array(x.memory.buffer, answer + 4, length));
    self.postMessage({ id, result: JSON.parse(text) });
  } catch (e) {
    self.postMessage({ id, crashed: String(e) });
  }
};

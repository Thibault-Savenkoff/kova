// Asks the worker to run a program; stops it (and starts a new one) when it takes too long or crashes.
const LIMIT_MS = 5000;

export function makeRunner(wasm) {
  let worker = null;
  let counter = 0;
  const start = () => (worker = new Worker(new URL('./worker.js', import.meta.url), { type: 'module' }));

  const once = (source, { french = false, run: execute = true, world } = {}) => {
    worker ??= start();
    const id = ++counter;
    return new Promise((resolve) => {
      const timer = setTimeout(() => {
        worker.terminate();
        worker = null;
        resolve({ ok: false, out: '', err: null, timeout: true, diags: [] });
      }, LIMIT_MS);
      worker.onmessage = ({ data }) => {
        if (data.id !== id) return;
        clearTimeout(timer);
        if (data.crashed) {
          worker.terminate();
          worker = null;
          const deep = /call stack|unreachable|memory/i.test(data.crashed);
          resolve({ ok: false, out: '', err: null, crashed: deep ? 'deep' : data.crashed, diags: [] });
        } else resolve(data.result);
      };
      worker.postMessage({ id, wasm, source, french, run: execute, world });
    });
  };

  // One at a time: the worker answers one question, so two examples on a page must wait their turn.
  let queue = Promise.resolve();
  return (source, options) => {
    const answer = queue.then(() => once(source, options));
    queue = answer.catch(() => {});
    return answer;
  };
}

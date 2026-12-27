import { asset } from '../../src/paths.mjs';

export const maxLength = 65536;

// A long graph search is synchronous inside Rust. Terminating the worker lets a new
// edit supersede it, including any completion requests still waiting in its queue.
export function createCompiler() {
  let worker;
  let next = 0;
  let rendering;
  const pending = new Map();

  function stop(message) {
    worker?.terminate();
    worker = null;
    rendering = null;
    for (const resolve of pending.values()) resolve(message ? { error: { message } } : null);
    pending.clear();
  }

  function start() {
    const current = new Worker(asset('compiler/worker.js'), { type: 'module' });
    current.onmessage = ({ data }) => {
      if (worker !== current) return;
      if (data.failed) {
        stop('The compiler stopped. Try a smaller diagram or retry.');
        return;
      }
      pending.get(data.id)?.(data.result);
      pending.delete(data.id);
    };
    current.onerror = () => {
      if (worker === current) stop('Could not load the compiler. Check your connection and retry.');
    };
    return current;
  }

  function request(data) {
    if (data.source.length > maxLength) {
      return Promise.resolve({ error: { message: 'The playground accepts up to 65,536 characters.' } });
    }
    const id = ++next;
    try {
      worker ??= start();
      worker.postMessage({ ...data, id });
    } catch {
      return Promise.resolve({ error: { message: 'Could not start the compiler in this browser.' } });
    }
    return new Promise(resolve => {
      const timeout = setTimeout(() => stop('Compilation exceeded 30 seconds. Try a smaller diagram.'), 30000);
      pending.set(id, result => {
        clearTimeout(timeout);
        resolve(result);
      });
    });
  }

  return {
    stop,
    complete: (source, position) => request({ source, position }),
    render(source, theme, lock) {
      if (rendering) stop();
      const job = request({ source, theme, lock });
      rendering = job;
      return job.finally(() => { if (rendering === job) rendering = null; });
    },
  };
}

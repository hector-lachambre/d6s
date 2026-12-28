import { asset } from '../../src/paths.ts';
import type { Completions, Position, RenderResult, Reply, Request, Theme } from '../../worker/protocol';

export const maxLength = 65536;
const loadError = 'Could not load the compiler. Check your connection and retry.';
export type Compiler = ReturnType<typeof createCompiler>;

// A graph search is synchronous inside Rust. A newer render can replace the worker
// without leaving promises pending or applying replies from a previous document.
export function createCompiler() {
  let worker: Worker | undefined;
  let next = 0;
  let rendering: Promise<RenderResult | null> | null = null;
  const pending = new Map<number, (response: Reply | null, error?: string) => void>();

  function stop(message?: string) {
    worker?.terminate();
    worker = undefined;
    rendering = null;
    for (const resolve of pending.values()) resolve(null, message);
    pending.clear();
  }

  function start() {
    const current = new Worker(asset('compiler/worker.js'), { type: 'module' });
    current.onmessage = ({ data }: MessageEvent<Reply>) => {
      if (worker !== current) return;
      if (data.kind === 'failed') {
        stop(data.stage === 'init' ? loadError : 'The compiler stopped. Try a smaller diagram or retry.');
        return;
      }
      pending.get(data.id)?.(data);
      pending.delete(data.id);
    };
    current.onerror = () => {
      if (worker === current) stop(loadError);
    };
    return current;
  }

  function request(data: Request): Promise<Reply | null> {
    const id = ++next;
    if (data.source.length > maxLength) {
      if (data.kind === 'complete') return Promise.resolve(null);
      const error = { message: 'The playground accepts up to 65,536 characters.' };
      return Promise.resolve({ id, kind: 'render', result: { error } });
    }
    return new Promise((resolve, reject) => {
      try {
        worker ??= start();
        worker.postMessage({ ...data, id });
      } catch {
        reject(new Error('Could not start the compiler in this browser.'));
        return;
      }
      const timeout = setTimeout(() => stop('Compilation exceeded 30 seconds. Try a smaller diagram.'), 30000);
      pending.set(id, (reply, message) => {
        clearTimeout(timeout);
        if (message) reject(new Error(message));
        else resolve(reply);
      });
    });
  }

  return {
    stop,
    async complete(source: string, position: Position): Promise<Completions | null> {
      // Only a render failure should interrupt editing.
      const reply = await request({ kind: 'complete', source, position }).catch(() => null);
      return reply?.kind === 'complete' ? reply.result : null;
    },
    render(source: string, theme: Theme | null, lock: string | null) {
      if (rendering) stop();
      const job = request({ kind: 'render', source, theme, lock })
        .then(reply => reply?.kind === 'render' ? reply.result : null)
        .catch((error: Error) => ({ error: { message: error.message }, retryable: true }));
      rendering = job;
      return job.finally(() => { if (rendering === job) rendering = null; });
    },
  };
}

import init, { render, complete } from './d6s.js';
import type { Request, Reply } from './protocol';

let ready: ReturnType<typeof init> | undefined;
const reply = (message: Reply) => self.postMessage(message);

self.onmessage = async ({ data }: MessageEvent<Request & { id: number }>) => {
  const { id, kind, source } = data;
  try {
    ready ??= init();
    await ready;
  } catch {
    return reply({ id, kind: 'failed', stage: 'init' });
  }

  try {
    if (kind === 'complete') {
      const { line, column } = data.position;
      reply({ id, kind, result: JSON.parse(complete(source, line, column)) });
    } else {
      reply({ id, kind, result: JSON.parse(render(source, data.theme, data.lock)) });
    }
  } catch {
    // A WebAssembly trap can leave the instance unusable. The client will replace it.
    reply({ id, kind: 'failed', stage: 'runtime' });
  }
};

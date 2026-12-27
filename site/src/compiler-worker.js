// Loaded as a module from the same directory as the generated wasm-bindgen files.
import init, { render, complete } from './d6s.js';

let ready;
self.onmessage = async ({ data }) => {
  const { id, source, theme, lock, position } = data;
  try {
    ready ??= init();
    await ready;
    const result = position
      ? complete(source, position.line, position.column)
      : render(source, theme, lock);
    self.postMessage({ id, result: JSON.parse(result) });
  } catch {
    // A WebAssembly trap can leave the instance unusable. The client will replace it.
    self.postMessage({ id, failed: true });
  }
};

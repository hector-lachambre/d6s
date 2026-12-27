const test = require('node:test');
const assert = require('node:assert/strict');
const { existsSync, readFileSync, readdirSync } = require('node:fs');
const { initSync, render, complete } = require('./out/compiler/d6s.js');

initSync({ module: readFileSync('out/compiler/d6s_bg.wasm') });

test('the browser compiler reproduces every reference SVG, including locked layouts', () => {
  for (const file of readdirSync('../examples').filter(name => name.endsWith('.d6s'))) {
    const path = '../examples/' + file;
    const source = readFileSync(path, 'utf8');
    const lock = existsSync(path + '.lock') ? readFileSync(path + '.lock', 'utf8') : null;
    const result = JSON.parse(render(source, null, lock));
    assert.ok(!result.error, file + ' ' + result.error?.message);
    assert.ok(result.svg === readFileSync(path.replace(/\.d6s$/, '.svg'), 'utf8'), file);
  }
});

test('the browser can search for a new layout, reuse it and report source positions', () => {
  const source = 'architecture "Quotes"\nservice web\nservice api\nweb -> api';
  const first = JSON.parse(render(source, 'dark'));
  assert.ok(first.lock);
  const next = JSON.parse(render(source.replace('Quotes', 'Totals'), 'dark', first.lock));
  assert.equal(next.lock, null);
  assert.match(next.svg, />Totals</);
  const { error } = JSON.parse(render(source + '\nweb -> missing', 'dark', first.lock));
  assert.deepEqual([error.line, error.column, error.length], [5, 8, 7]);
  const { start, options } = JSON.parse(complete(source + '\n  ser', 5, 6));
  assert.equal(start, 3);
  assert.ok(options.some(item => item.label === 'service' && item.snippet.includes('name')));
});

const test = require('node:test');
const assert = require('node:assert/strict');
const { existsSync, readFileSync, readdirSync } = require('node:fs');
const { join } = require('node:path');
const { examples } = require('./src/catalog.mjs');

const root = join(__dirname, 'out');
const base = process.env.NEXT_PUBLIC_BASE_PATH || '';
const read = file => readFileSync(join(root, file), 'utf8');
const manual = readdirSync(join(root, 'docs'), { recursive: true })
  .filter(name => name.endsWith('.html')).map(name => 'docs/' + name.replaceAll('\\', '/'));

test('every diagram type and view has a searchable reference page', () => {
  const search = JSON.parse(read('docs/search.json'));
  assert.equal(search.length, manual.length);
  for (const { path } of search) {
    const folder = path ? 'docs/' + path : 'docs';
    const html = read(folder + '/index.html');
    assert.ok(html.includes('aria-current="page"'), folder);
    assert.match(html, /<meta name="description" content="[^"]+"/, folder);
    assert.ok(read(folder + '/index.txt').length, 'Missing Next.js payload for ' + folder);
  }
  for (const example of examples.flatMap(item => [item, ...item.views])) {
    const { reference, file, anchor } = example;
    const doc = read('docs/' + reference + '/index.html');
    assert.ok(search.some(item => item.path === reference), reference);
    assert.ok(doc.includes('/' + file + '.svg'), file);
    if (anchor) assert.ok(doc.includes('id="' + anchor + '"'), anchor);
    assert.ok(doc.includes('class="source"'), reference);
    for (const ext of ['.svg', '.d6s']) assert.ok(read('examples/' + file + ext).length);
  }
  assert.ok(read('docs/kinds/index.html').includes('/docs/kinds/pyramid/'));
  assert.ok(read('docs/language/index.html').includes('data-icon="gateway"'));
});

test('exported routes, assets and anchors resolve under the configured base path', () => {
  const html = new Map(['index.html', ...manual].map(path => [path, read(path)]));
  for (const [page, content] of html) {
    const markup = content.replace(/<link rel="preconnect"[^>]*>/g, '');
    for (const [, url] of markup.matchAll(/\b(?:href|src)="([^"]+)"/g)) {
      if (/^(https:|data:)/.test(url)) continue;
      const message = page + ' links to ' + url;
      const { pathname, hash } = new URL(url, 'https://example.test' + base + '/' + page);
      assert.ok(pathname.startsWith(base + '/'), message);
      const target = pathname.slice(base.length + 1) + (pathname.endsWith('/') ? 'index.html' : '');
      assert.ok(existsSync(join(root, target)), message);
      if (hash && html.has(target)) assert.ok(html.get(target).includes('id="' + hash.slice(1) + '"'), message);
    }
  }
  assert.ok(read('three-LICENSE.txt').length);
});

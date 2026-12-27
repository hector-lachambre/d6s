const test = require('node:test');
const assert = require('node:assert/strict');
const { existsSync, readFileSync, readdirSync } = require('node:fs');
const { dirname, join, relative, resolve } = require('node:path');
const examples = require('./catalog.cjs');

const root = resolve(__dirname, '..', process.env.SITE_OUTPUT || '.');
const read = path => readFileSync(join(root, path), 'utf8');
const manual = readdirSync(join(root, 'docs'), { recursive: true })
  .filter(name => name.endsWith('.html')).map(name => join('docs', name));

test('every diagram type and view has a searchable reference page', () => {
  const search = JSON.parse(read('site/dist/search.js').slice('const entries = '.length, -2));
  assert.equal(search.length, manual.length);
  for (const example of examples.flatMap(item => [item, ...item.views])) {
    const { reference, file, anchor } = example;
    const doc = read('docs/' + reference + '.html');
    assert.ok(search.some(item => item.path === reference), reference);
    assert.ok(doc.includes('/' + file + '.svg'), file);
    if (anchor) assert.ok(doc.includes('id="' + anchor + '"'), anchor);
    assert.ok(doc.includes('class="source"'), reference);
  }
  assert.ok(read('docs/kinds/index.html').includes('pyramid.html'));
  assert.ok(read('docs/language.html').includes('data-icon="gateway"'));
});

test('static pages resolve links, images, scripts and section anchors under a project subpath', () => {
  const html = new Map(['index.html', ...manual].map(path => [path, read(path)]));
  for (const [page, content] of html) {
    for (const [, url] of content.matchAll(/\b(?:href|src|data-light|data-dark)="([^"]+)"/g)) {
      if (/^https:/.test(url)) continue;
      const [path, fragment] = url.split('#');
      const target = path ? relative(root, resolve(root, dirname(page), path)) : page;
      const message = page + ' links to ' + url;
      assert.ok(!target.startsWith('..') && existsSync(join(root, target)), message);
      if (fragment && html.has(target)) assert.ok(html.get(target).includes('id="' + fragment + '"'), message);
    }
  }
  for (const asset of ['contours.js', 'three-LICENSE.txt']) assert.ok(read('site/dist/' + asset).length);
});

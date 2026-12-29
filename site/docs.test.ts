import test from 'node:test';
import assert from 'node:assert/strict';
import { existsSync, readFileSync, readdirSync } from 'node:fs';
import { join } from 'node:path';
import type { SearchEntry } from './src/docs';
import { examples } from './src/catalog.ts';
import { references } from './src/metadata.ts';
import { siteUrl, doc as docPath } from './src/paths.ts';

const root = join(import.meta.dirname, 'out');
const base = process.env.NEXT_PUBLIC_BASE_PATH || '';
const read = (file: string) => readFileSync(join(root, file), 'utf8');
const manual = readdirSync(join(root, 'docs'), { recursive: true, encoding: 'utf8' })
  .filter(name => name.endsWith('.html')).map(name => 'docs/' + name.replaceAll('\\', '/'));

test('every diagram type and view has a searchable reference page', () => {
  const search: SearchEntry[] = JSON.parse(read('docs/search.json'));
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
    assert.ok(read('examples/dark/' + file + '.svg').length);
    for (const ext of ['.svg', '.d6s']) assert.ok(read('examples/' + file + ext).length);
  }
  assert.ok(read('docs/kinds/index.html').includes('/docs/kinds/pyramid/'));
  assert.ok(read('docs/language/index.html').includes('data-icon="gateway"'));
  assert.ok(read('docs/language/index.html').includes('<span>EBNF</span>'));
});

test('every page describes itself to search engines and is in the sitemap', () => {
  const sitemap = read('sitemap.xml');
  const descriptions = new Set<string>();
  const paths = ['index.html', 'playground/index.html', ...manual];
  for (const path of paths) {
    const html = read(path);
    const url = siteUrl + path.replace(/index\.html$/, '');
    const description = html.match(/<meta name="description" content="([^"]+)"/)?.[1] ?? '';
    assert.match(description, /^.{50,170}\.$/, path);
    assert.equal(html.match(/<title>/g)?.length, 1, path);
    descriptions.add(description);
    assert.ok(html.includes('<link rel="canonical" href="' + url + '"/>'), path);
    assert.ok(html.includes('<meta property="og:image" content="' + siteUrl + 'assets/brand/social-preview.png"/>'), path);
    assert.ok(sitemap.includes('<loc>' + url + '</loc>'), path);
  }
  assert.equal(descriptions.size, paths.length);
  for (const path of Object.keys(references)) assert.ok(paths.includes('docs/' + path + '/index.html'), path);
  assert.equal(sitemap.match(/<loc>/g)?.length, paths.length);
  assert.ok(read('robots.txt').includes('Sitemap: ' + siteUrl + 'sitemap.xml'));
});

test('LLM references include annotated examples, all reference pages and working absolute links', () => {
  const index = read('llms.txt');
  const full = read('llms-full.txt');
  for (const { file, reference, anchor } of examples.flatMap(item => [item, ...item.views])) {
    const source = 'examples/' + file + '.d6s';
    assert.match(read(source), /^# .+/m, source);
    assert.ok(index.includes(siteUrl + source), source);
    const url = siteUrl + docPath(reference).slice(1);
    assert.ok(index.includes(url + (anchor ? '#' + anchor : '')), reference);
    assert.ok(full.includes('\n' + url + '\n'), reference);
  }
  assert.ok(full.includes(read('examples/photo-upload.d6s')));
  for (const [, href] of (index + full).matchAll(/\]\(([^)\s]+)\)/g)) {
    assert.ok(href.startsWith('https://'), href);
    if (!href.startsWith(siteUrl)) continue;
    const [path, anchor] = href.slice(siteUrl.length).split('#');
    const target = !path || path.endsWith('/') ? path + 'index.html' : path;
    assert.ok(existsSync(join(root, target)), href);
    if (anchor) assert.ok(read(target).includes('id="' + anchor + '"'), href);
  }
});

test('exported routes, assets and anchors resolve under the configured base path', () => {
  const html = new Map(['index.html', 'playground/index.html', ...manual].map(path => [path, read(path)]));
  for (const [page, content] of html) {
    const markup = content.replace(/<link rel="preconnect"[^>]*>/g, '');
    for (const [, url] of markup.matchAll(/\b(?:href|src)="([^"]+)"/g)) {
      if (/^(https:|data:)/.test(url)) continue;
      const message = page + ' links to ' + url;
      const { pathname, hash } = new URL(url, 'https://example.test' + base + '/' + page);
      assert.ok(pathname.startsWith(base + '/'), message);
      const target = pathname.slice(base.length + 1) + (pathname.endsWith('/') ? 'index.html' : '');
      assert.ok(existsSync(join(root, target)), message);
      if (hash && html.has(target)) assert.ok(html.get(target)!.includes('id="' + hash.slice(1) + '"'), message);
    }
  }
  assert.ok(read('three-LICENSE.txt').length);
});

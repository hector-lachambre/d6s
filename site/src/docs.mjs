import { readFileSync } from 'node:fs';
import { posix } from 'node:path';
import { doc, repo, siteUrl } from './paths.mjs';
import { examples, exampleGroups as groups } from './catalog.mjs';

const views = examples.flatMap(item => item.views).filter(v => v.reference.startsWith('views/'));

export const sections = {
  'Getting started': [
    ['', 'Your first diagram'],
    ['llms', 'Using d6s with LLMs'],
    ['cli', 'Command line'],
  ],
  'Reference': [
    ['language', 'Language'],
    ['composition', 'Composition'],
    ['versions', 'Version comparison'],
    ['views', 'Diagram views'],
    ['kinds', 'Diagram types'],
  ],
  ...Object.fromEntries(Object.entries(groups).map(([name, list]) =>
    [name, list.map(item => [item.reference, item.label])])),
  'Views': views.map(view => [view.reference, view.label]),
};
export const pages = Object.entries(sections).flatMap(([section, list]) =>
  list.map(([path, label]) => ({ path, label, section })));

export const slug = text => text.toLowerCase().replace(/[^a-z0-9]+/g, '-').replace(/^-|-$/g, '');

export function headingText(line) {
  return line.replace(/^## /, '').replace(/[\x60*_]/g, '');
}

export function readPage(page) {
  const { path } = page;
  if (path === 'kinds') {
    const toc = Object.keys(groups).map(text => ({ id: slug(text), text }));
    return { title: page.label, toc, text: Object.keys(groups).join(' ') };
  }
  const file = path === 'views' ? 'views/README' : path || 'index';
  const raw = readFileSync('../docs/' + file + '.md', 'utf8').replaceAll('\r\n', '\n');
  const title = raw.match(/^# (.+)/)[1];
  const body = raw.slice(title.length + 2).trim()
    .replace(/<picture>[\s\S]*?<\/picture>/, '![Built-in icons](images/icons.svg)');
  const toc = Array.from(body.matchAll(/^## .+$/gm), ([heading]) => {
    const text = headingText(heading);
    return { id: slug(text), text };
  });
  const text = body.replace(/!?\[([^\]]*)\]\([^)]+\)/g, '$1').replace(/[`#|]/g, ' ').replace(/\s+/g, ' ').trim();
  return { file, title, body, text, toc };
}

// Rooted paths are application routes. Relative paths point to static files.
export function reference(href, source) {
  if (href === siteUrl + 'playground/') return '/playground/';
  if (href.startsWith(siteUrl)) return href.slice(siteUrl.length);
  if (href.startsWith('#') || href.startsWith('https:')) return href;
  const [relative, hash] = href.split('#');
  const target = posix.join('docs', posix.dirname(source), relative);
  const fragment = hash ? '#' + hash : '';
  if (target === 'README.md') {
    if (hash === 'kinds-of-diagrams') return doc('kinds');
    if (hash === 'installation' || hash === 'vs-code') return '/#install';
  }
  if (target.startsWith('docs/') && target.endsWith('.md')) {
    return doc(target.slice(5, -3).replace(/\/README$/, '')) + fragment;
  }
  if (target.startsWith('examples/')) return target;
  return repo + '/blob/main/' + target + fragment;
}

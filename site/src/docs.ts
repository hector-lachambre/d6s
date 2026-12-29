import { readFileSync } from 'node:fs';
import { posix } from 'node:path';
import { doc, repo, siteUrl } from './paths.ts';
import { examples, exampleGroups as groups } from './catalog.ts';

const views = examples.flatMap(item => item.views).filter(v => v.reference.startsWith('views/'));

export type Sections = Record<string, [path: string, label: string][]>;
export type Heading = { id: string; text: string };
export type Page = { path: string; label: string; section: string };
export type SearchEntry = Page & { title: string; text: string; toc: Heading[] };

export const sections: Sections = {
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
    [name, list.map((item): [string, string] => [item.reference, item.label])])),
  'Views': views.map(view => [view.reference, view.label]),
};
export const pages: Page[] = Object.entries(sections).flatMap(([section, list]) =>
  list.map(([path, label]) => ({ path, label, section })));

export const slug = (text: string) => text.toLowerCase().replace(/[^a-z0-9]+/g, '-').replace(/^-|-$/g, '');

export function headingText(line: string) {
  return line.replace(/^## /, '').replace(/[\x60*_]/g, '');
}

const plain = (markdown: string) => markdown.replace(/!?\[([^\]]*)\]\([^)]+\)/g, '$1').replace(/[`#|]/g, ' ').replace(/\s+/g, ' ').trim();

// Search engines show about 160 characters: keep the whole sentences of the introduction that fit.
function summary(body: string) {
  const introduction = body.split('\n\n', 1)[0].replaceAll('`', '');
  let text = '';
  for (const [sentence] of plain(introduction).matchAll(/\S.*?[.!?](?=\s|$)/g)) {
    const longer = (text + ' ' + sentence).trim();
    if (longer.length > 160) break;
    text = longer;
  }
  return text;
}

export function readPage(page: Page) {
  const { path } = page;
  if (path === 'kinds') {
    const toc = Object.keys(groups).map(text => ({ id: slug(text), text }));
    return { file: 'kinds/README', body: '', title: page.label, toc, text: Object.keys(groups).join(' '),
      description: 'All the diagram types of d6s, with a drawing and an example source for each: software, cloud, processes, planning and charts.' };
  }
  const file = path === 'views' ? 'views/README' : path || 'index';
  const raw = readFileSync('../docs/' + file + '.md', 'utf8').replaceAll('\r\n', '\n');
  const title = raw.match(/^# (.+)/)?.[1];
  if (!title) throw new Error('Missing document title in ' + file);
  const body = raw.slice(title.length + 2).trim()
    .replace(/<picture>[\s\S]*?<\/picture>/, '![Built-in icons](images/icons.svg)');
  const toc = Array.from(body.matchAll(/^## .+$/gm), ([heading]) => {
    const text = headingText(heading);
    return { id: slug(text), text };
  });
  return { file, title, body, text: plain(body), toc, description: summary(body) };
}

// Rooted paths are application routes. Relative paths point to static files.
export function reference(href: string, source: string) {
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

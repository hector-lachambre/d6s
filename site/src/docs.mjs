import { readdirSync, readFileSync, writeFileSync } from 'node:fs';
import { basename } from 'node:path';
import { Marked, Renderer } from 'marked';
import examples from '../catalog.cjs';

const repo = 'https://github.com/hector-lachambre/d6s';
const read = file => readFileSync(file, 'utf8');
const escape = text => text.replaceAll('&', '&amp;').replaceAll('<', '&lt;').replaceAll('>', '&gt;').replaceAll('"', '&quot;');
const slug = text => text.toLowerCase().replace(/[^a-z0-9]+/g, '-').replace(/^-|-$/g, '');
const groups = Object.groupBy(examples, item => item.group);
const views = examples.flatMap(item => item.views).filter(v => v.reference.startsWith('views/'));

const sections = {
  'Getting started': [
    ['index', 'Your first diagram'],
    ['cli', 'Command line'],
  ],
  'Reference': [
    ['language', 'Language'],
    ['composition', 'Composition'],
    ['versions', 'Version comparison'],
    ['views/index', 'Diagram views'],
    ['kinds/index', 'Diagram types'],
  ],
  ...Object.fromEntries(Object.entries(groups).map(([name, list]) =>
    [name, list.map(item => [item.reference, item.label])])),
  'Views': views.map(view => [view.reference, view.label]),
};
const pages = Object.entries(sections).flatMap(([section, list]) =>
  list.map(([path, label]) => ({ path, label, section })));

function gallery() {
  const overview = Object.entries(groups).map(([group, list]) => {
    const cards = list.map(({ kind, file, label }) => `<a href="${kind}.html">
      <img alt="" src="../../site/dist/dark/${file}.svg" loading="lazy"><span>${label}</span></a>`);
    return `## ${group}\n\n<div class="gallery">${cards.join('')}</div>`;
  });
  return `# Diagram types

Choose a diagram to see its syntax, example source and layout options. Use a [view](../views/README.md) to change the layout while keeping the same statements.

${overview.join('\n\n')}`;
}

function icons() {
  const buttons = readdirSync('../assets/icons').filter(f => f.endsWith('.svg')).map(file => {
    const name = basename(file, '.svg');
    return `<button type="button" data-icon="${name}" aria-label="Copy icon: ${name}">${read('../assets/icons/' + file)}${name}</button>`;
  });
  return `<p>Choose an icon to copy its option.</p><div class="icons">${buttons.join('')}</div>`;
}

function href(link) {
  if (link === '../README.md#kinds-of-diagrams') return 'kinds/index.html';
  if (/^\.\.\/(README\.md|themes\/|assets\/)/.test(link)) return repo + '/blob/main/' + link.slice(3);
  if (link.startsWith('https:')) return link;
  return link.replace(/README\.md$/, 'index.html').replace(/\.md(?=#|$)/, '.html');
}

function diagram({ href, text }, base, sources) {
  const file = basename(href);
  const src = base + '../site/dist/dark/' + file;
  const source = href.replace(/\.svg$/, '.d6s');
  sources.add('examples/' + basename(source));
  return `<figure data-light="${href}" data-dark="${src}">
    <a class="drawing" href="${src}" aria-label="Expand diagram: ${escape(text)}"><img src="${src}" alt="${escape(text)}"></a>
    <figcaption><button type="button" class="theme">Light theme</button>
      <a href="${source}" download>.d6s</a><a href="${src}" class="svg" download>SVG</a><a href="${src}" class="expand">Expand ↗</a></figcaption>
  </figure>`;
}

function article(page, base, sources) {
  const { path } = page;
  const md = path === 'kinds/index' ? gallery() : read('../docs/' + (path === 'views/index' ? 'views/README' : path) + '.md');
  const title = md.match(/^# (.+)/)[1];
  const toc = [];
  const marked = new Marked({
    walkTokens(token) {
      if (token.type === 'link') token.href = href(token.href);
    },
    renderer: {
      heading({ text, tokens, depth }) {
        const id = slug(text);
        if (depth === 2) toc.push({ id, text });
        return `<h${depth} id="${id}">${this.parser.parseInline(tokens)}</h${depth}>`;
      },
      paragraph({ tokens }) {
        if (tokens.length === 1 && tokens[0].type === 'image') return diagram(tokens[0], base, sources);
        return false;
      },
      code({ text, lang }) {
        const shell = lang === 'sh' || text.startsWith('d6s ');
        return `<div class="snippet"><div><span>${shell ? 'Shell' : 'd6s'}</span><button type="button" data-copy>Copy</button></div>
          <pre tabindex="0"><code class="${shell ? 'shell' : 'source'}">${escape(text)}</code></pre></div>`;
      },
      table(token) {
        return `<div class="table" tabindex="0">${Renderer.prototype.table.call(this, token)}</div>`;
      },
    },
  });
  const html = marked.parse(md).replace(/<picture>[^]*?src="images\/icons.svg"[^]*?<\/picture>/, icons);
  const text = html.replace(/<(h1|figcaption)\b[^>]*>[\s\S]*?<\/\1>/g, ' ').replace(/<button [^>]*data-copy>Copy<\/button>/g, '')
    .replace(/<[^>]+>/g, ' ').replace(/\s+/g, ' ').trim()
    .replaceAll('&quot;', '"').replaceAll('&lt;', '<').replaceAll('&gt;', '>').replaceAll('&amp;', '&');
  return { title, html, toc, text };
}

function navigation(page, base) {
  return Object.entries(sections).map(([name, list]) => {
    const links = list.map(([path, label]) =>
      `<a href="${base}${path}.html"${path === page.path ? ' aria-current="page"' : ''}>${label}</a>`).join('');
    if (name === 'Getting started' || name === 'Reference') return `<strong>${name}</strong>${links}`;
    return `<details${page.section === name ? ' open' : ''}><summary>${name}</summary>${links}</details>`;
  }).join('');
}

function documentPage(page, index, base, { title, html, toc }) {
  const root = base + '../';
  const adjacent = (item, direction) => item
    ? `<a href="${base}${item.path}.html"><small>${direction}</small>${item.label}</a>` : '<span></span>';
  const links = toc.map(({ id, text }) => `<a href="#${id}">${escape(text)}</a>`).join('');
  return `<!doctype html>
<html lang="en">
<head>
  <meta charset="utf-8">
  <meta name="viewport" content="width=device-width, initial-scale=1">
  <title>${escape(title)} | d6s documentation</title>
  <link rel="icon" href="${root}assets/brand/icon.svg">
  <link rel="stylesheet" href="${root}site/docs.css">
  <script defer src="${root}site/highlight.js"></script>
  <script defer src="${root}site/dist/search.js"></script>
  <script defer src="${root}site/docs.js"></script>
</head>
<body>
  <a class="skip" href="#content">Skip to content</a>
  <header><div>
    <button id="menu" aria-label="Navigation" aria-expanded="false" aria-controls="sections">☰</button>
    <a href="${root}index.html" aria-label="d6s home"><img src="${root}assets/brand/logo-dark.svg" width="56" height="34" alt="d6s"></a>
    <a class="brand" href="${base}index.html">Documentation</a>
    <button id="search" aria-label="Search docs" aria-haspopup="dialog">
      <svg width="18" height="18" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><circle cx="10" cy="10" r="7"/><path d="M15 15L22 22"/></svg>
      <span>Search docs</span><kbd aria-hidden="true">/</kbd>
    </button>
    <a class="home" href="${root}index.html#examples">Examples</a>
    <a class="home" href="${repo}">GitHub ↗</a>
  </div></header>
  <div class="layout">
    <nav id="sections" aria-label="Documentation">${navigation(page, base)}</nav>
    <main id="content">
      <div class="crumb"><a href="${base}index.html">Docs</a> / ${page.section}</div>
      <article>${html}</article>
      <nav class="pagination" aria-label="Adjacent pages">
        ${adjacent(pages[index - 1], '← Previous')}${adjacent(pages[index + 1], 'Next →')}
      </nav>
    </main>
    <aside>${links ? '<strong>On this page</strong>' + links : ''}
      <a class="guide" href="${base}kinds/index.html">Diagram types</a>
      <a href="${base}language.html#icons">Icon library</a>
      <a href="${base}cli.html">CLI reference</a>
    </aside>
  </div>
  <dialog id="finder" aria-label="Search documentation">
    <form method="dialog"><input autofocus type="search" aria-label="Search documentation" placeholder="Search guides, diagrams and options" autocomplete="off"><button>Close</button></form>
    <span class="sr-only" role="status"></span>
    <div id="results" data-base="${base}"></div>
  </dialog>
  <dialog id="zoom" aria-label="Diagram preview">
    <form method="dialog"><button type="button" id="size">Actual size</button><button>Close</button></form>
    <img alt="">
  </dialog>
  <div id="status" role="status"></div>
</body>
</html>\n`;
}

export function renderDocs() {
  const sources = new Set();
  const search = pages.map((page, index) => {
    const base = page.path.includes('/') ? '../' : './';
    const content = article(page, base, sources);
    writeFileSync('../docs/' + page.path + '.html', documentPage(page, index, base, content));
    return { ...page, title: content.title, text: content.text, toc: content.toc };
  });
  return { search, sources };
}

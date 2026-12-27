import { readFileSync, readdirSync } from 'node:fs';
import { posix } from 'node:path';
import Link from 'next/link';
import Markdown from 'react-markdown';
import remarkGfm from 'remark-gfm';
import { exampleGroups as groups } from '../src/catalog.mjs';
import { headingText, pages, readPage, slug } from '../src/docs.mjs';
import { asset, doc, repo } from '../src/paths.mjs';
import Copy from './Copy';
import Diagram from './Diagram';
import Source from './Source';
import Contents from './Contents';

function DiagramTypes() {
  return <>
    <p>Choose a diagram to see its syntax, example source and layout options. Use a <Link href={doc('views')}>view</Link> to change the layout while keeping the same statements.</p>
    {Object.entries(groups).map(([group, items]) => <section key={group}>
      <h2 id={slug(group)}>{group}</h2>
      <div className="gallery">
        {items.map(({ reference, file, label }) => <Link key={file} prefetch={false} href={doc(reference)}>
          <img alt="" src={asset('examples/dark/' + file + '.svg')} loading="lazy" /><span>{label}</span>
        </Link>)}
      </div>
    </section>)}
  </>;
}

function Icons() {
  const files = readdirSync('../assets/icons').filter(file => file.endsWith('.svg'));
  return <>
    <p>Choose an icon to copy its option.</p>
    <div className="icons">{files.map(file => {
      const name = posix.basename(file, '.svg');
      const svg = readFileSync('../assets/icons/' + file, 'utf8');
      return <Copy key={name} icon={name} text={'icon: ' + name} label={'Copy icon: ' + name}>
        <span aria-hidden="true" dangerouslySetInnerHTML={{ __html: svg }} />{name}
      </Copy>;
    })}</div>
  </>;
}

// Resolve links against the source Markdown, independently of the exported URL.
function ReferenceLink({ href, source, children }) {
  if (href.startsWith('#')) return <Link href={href}>{children}</Link>;
  if (href.startsWith('https:')) return <a href={href}>{children}</a>;
  const [relative, hash] = href.split('#');
  const target = posix.join('docs', posix.dirname(source), relative);
  const fragment = hash ? '#' + hash : '';
  if (target === 'README.md') {
    if (hash === 'kinds-of-diagrams') return <Link href={doc('kinds')}>{children}</Link>;
    if (hash === 'installation' || hash === 'vs-code') return <Link href="/#install">{children}</Link>;
  }
  if (target.startsWith('docs/') && target.endsWith('.md')) {
    const path = target.slice(5, -3).replace(/\/README$/, '');
    return <Link href={doc(path) + fragment}>{children}</Link>;
  }
  if (target.startsWith('examples/')) return <a href={asset(target)} download={target.endsWith('.d6s')}>{children}</a>;
  return <a href={repo + '/blob/main/' + target + fragment}>{children}</a>;
}

function Snippet({ node }) {
  const code = node.children[0];
  const text = code.children[0].value.replace(/\n$/, '');
  const shell = code.properties.className?.includes('language-sh') || text.startsWith('d6s ');
  return <div className="snippet">
    <div><span>{shell ? 'Shell' : 'd6s'}</span><Copy text={text} target="">Copy</Copy></div>
    <pre tabIndex={0}>{shell ? <code>{text}</code> : <Source text={text} />}</pre>
  </div>;
}

function Article({ body, file }) {
  return <Markdown remarkPlugins={[remarkGfm]} components={{
    a: ({ children, href }) => <ReferenceLink source={file} href={href}>{children}</ReferenceLink>,
    h2: ({ children, node }) => {
      const { start, end } = node.position;
      const id = slug(headingText(body.slice(start.offset, end.offset)));
      return <h2 id={id}>{children}</h2>;
    },
    table: ({ children }) => <div className="table" tabIndex={0}><table>{children}</table></div>,
    pre: Snippet,
    p: ({ node, children }) => {
      const image = node.children[0];
      if (node.children.length !== 1 || image.tagName !== 'img') return <p>{children}</p>;
      const { src, alt } = image.properties;
      if (src === 'images/icons.svg') return <Icons />;
      return <Diagram file={posix.basename(src, '.svg')} alt={alt} />;
    },
  }}>{body}</Markdown>;
}

function Adjacent({ page, direction }) {
  if (!page) return <span />;
  return <Link href={doc(page.path)}><small>{direction}</small>{page.label}</Link>;
}

export default function ManualPage({ page }) {
  const index = pages.indexOf(page);
  const { title, file, body, toc } = readPage(page);
  return <>
    <main id="content" tabIndex={-1}>
      <div className="crumb"><Link href={doc()}>Docs</Link> / {page.section}</div>
      <article>
        <h1 id={slug(title)}>{title}</h1>
        {page.path === 'kinds' ? <DiagramTypes /> : <Article body={body} file={file} />}
      </article>
      <nav className="pagination" aria-label="Adjacent pages">
        <Adjacent page={pages[index - 1]} direction="← Previous" />
        <Adjacent page={pages[index + 1]} direction="Next →" />
      </nav>
    </main>
    <aside>
      <Contents path={page.path} headings={toc} />
      <Link className="guide" href={doc('kinds')}>Diagram types</Link>
      <Link href={doc('language') + '#icons'}>Icon library</Link>
      <Link href={doc('cli')}>CLI reference</Link>
    </aside>
  </>;
}

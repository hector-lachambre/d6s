import { readFileSync, readdirSync } from 'node:fs';
import { posix } from 'node:path';
import Link from 'next/link';
import type { Element } from 'hast';
import type { Page } from '../src/docs';
import Markdown from 'react-markdown';
import remarkGfm from 'remark-gfm';
import { exampleGroups as groups } from '../src/catalog.ts';
import { headingText, pages, readPage, reference, slug } from '../src/docs.ts';
import { asset, doc } from '../src/paths.ts';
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

function ReferenceLink({ href = '', source, children }: { href?: string; source: string; children?: React.ReactNode }) {
  const url = reference(href, source);
  if (url.startsWith('https:')) return <a href={url}>{children}</a>;
  if (url.startsWith('/') || url.startsWith('#')) return <Link href={url} prefetch={url === '/playground/' ? false : null}>{children}</Link>;
  return <a href={asset(url)} download={url.endsWith('.d6s')}>{children}</a>;
}

function Snippet({ node, children }: { node?: Element; children?: React.ReactNode }) {
  const code = node?.children[0];
  if (code?.type !== 'element' || code.children[0]?.type !== 'text') return <pre>{children}</pre>;
  const text = code.children[0].value.replace(/\n$/, '');
  const classes = Array.isArray(code.properties.className) ? code.properties.className : [];
  const shell = classes.includes('language-sh') || text.startsWith('d6s ');
  const prompt = classes.includes('language-prompt');
  const grammar = classes.includes('language-ebnf');
  const label = prompt ? 'Prompt' : shell ? 'Shell' : grammar ? 'EBNF' : 'd6s';
  return <div className="snippet">
    <div><span>{label}</span><Copy text={text} target="">Copy</Copy></div>
    <pre tabIndex={0} className={prompt ? 'prompt' : undefined}>
      {prompt || shell || grammar ? <code>{text}</code> : <Source text={text} />}
    </pre>
  </div>;
}

function Article({ body, file }: { body: string; file: string }) {
  return <Markdown remarkPlugins={[remarkGfm]} components={{
    a: ({ children, href }) => <ReferenceLink source={file} href={href}>{children}</ReferenceLink>,
    h2: ({ children, node }) => {
      if (!node?.position) return <h2>{children}</h2>;
      const { start, end } = node.position;
      const id = slug(headingText(body.slice(start.offset, end.offset)));
      return <h2 id={id}>{children}</h2>;
    },
    table: ({ children }) => <div className="table" tabIndex={0}><table>{children}</table></div>,
    pre: Snippet,
    p: ({ node, children }) => {
      const image = node?.children[0];
      if (node?.children.length !== 1 || image?.type !== 'element' || image.tagName !== 'img') return <p>{children}</p>;
      const { src, alt } = image.properties;
      if (typeof src !== 'string') return <p>{children}</p>;
      if (src === 'images/icons.svg') return <Icons />;
      return <Diagram file={posix.basename(src, '.svg')} alt={String(alt ?? '')} />;
    },
  }}>{body}</Markdown>;
}

function Adjacent({ page, direction }: { page?: Page; direction: string }) {
  if (!page) return <span />;
  return <Link href={doc(page.path)}><small>{direction}</small>{page.label}</Link>;
}

export default function ManualPage({ page }: { page: Page }) {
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

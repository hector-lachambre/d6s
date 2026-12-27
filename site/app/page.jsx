import Link from 'next/link';
import { examples, exampleGroups } from '../src/catalog.mjs';
import { asset, siteUrl } from '../src/paths.mjs';
import Contours from '../components/Contours';
import Film from '../components/Film';
import Gallery from '../components/Gallery';
import Install from '../components/Install';
import '../film.css';
import '../page.css';

export const metadata = {
  description: 'Compile text into SVG and PNG diagrams with d6s. Watch the layout engine compare arrangements, explore diagram types and build your first diagram.',
  openGraph: {
    title: 'd6s | Diagrams as code',
    description: 'Write plain text, compare layouts and compile diagrams to SVG and PNG.',
    images: [siteUrl + 'assets/brand/social-preview.png'],
  },
  twitter: { card: 'summary_large_image' },
};

export default function Home() {
  const source = examples.find(example => example.file === 'order-processing').source;
  return <div id="top" className="landing" data-animation="film" data-layout="site" data-palette="dark">
    <Link className="skip" href="/#main">Skip to content</Link>
    <svg xmlns="http://www.w3.org/2000/svg" width="0" height="0" className="symbols" aria-hidden="true">
      <defs>
        <path id="code" d="m7 6-6 6 6 6m10-12 6 6-6 6M14 3l-4 18"/>
        <path id="external" d="M6 18 18 6M6 6h12v12"/>
        <path id="download" d="M12 3v12m-5-5 5 5 5-5M4 16v3a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2v-3"/>
        <path id="terminal" d="m4 5 7 7-7 7m9-1h7"/>
        <path id="copy" d="M10 8h9q2 0 2 2v9q0 2-2 2h-9q-2 0-2-2v-9q0-2 2-2ZM15 5V4q0-2-2-2H5Q3 2 3 4v9q0 2 2 2"/>
        <path id="check" d="m4 12 5 5L20 6"/>
        <path id="expand" d="M8 4H4v4m12-4h4v4M4 16v4h4m12-4v4h-4"/>
        <path id="close" d="m5 5 14 14m0-14L5 19"/>
        <path id="play" fill="currentColor" d="m6 4 13 8-13 8Z"/>
        <path id="pause" strokeWidth="3.5" d="M8 5v14M16 5v14"/>
        <path id="replay" d="M3 11a9 9 0 1 1 2.5 7M3 4v7h7"/>
      </defs>
    </svg>

    <header className="wrap">
      <Link href="/#top" aria-label="d6s home"><img src={asset('assets/brand/logo-dark.svg')} alt="d6s" width="69" height="40" /></Link>
      <nav aria-label="Main">
        <Link href="/#examples">Examples</Link>
        <Link href="/docs/">Documentation</Link>
        <Link href="/#install" className="download">
          <svg viewBox="0 0 24 24"><use href="#download"/></svg>Download
        </Link>
      </nav>
    </header>

    <main id="main" tabIndex={-1}>
      <div className="hero">
        <Contours />
        <section className="intro" aria-labelledby="title">
          <h1 id="title">Diagrams as code</h1>
          <p>Describe your system in plain text. d6s places the nodes, routes the links and exports your diagram as SVG or PNG.</p>
          <div className="actions">
            <Link className="button primary" href="/playground/" prefetch={false}><svg viewBox="0 0 24 24"><use href="#terminal"/></svg>Open playground</Link>
            <a className="github" target="_blank" rel="noopener" href="https://github.com/hector-lachambre/d6s">
              <svg viewBox="0 0 24 24" fill="currentColor" stroke="none"><path d="M12 .7a11.6 11.6 0 0 0-3.66 22.6c.58.1.79-.25.79-.56v-2.16c-3.22.7-3.9-1.37-3.9-1.37-.52-1.34-1.28-1.69-1.28-1.69-1.05-.72.08-.71.08-.71 1.17.08 1.78 1.19 1.78 1.19 1.03 1.78 2.72 1.26 3.38.96.1-.75.41-1.26.74-1.55-2.57-.29-5.28-1.29-5.28-5.73 0-1.27.45-2.3 1.19-3.11-.12-.29-.51-1.47.11-3.07 0 0 .98-.31 3.19 1.19a11.2 11.2 0 0 1 5.81 0c2.21-1.5 3.18-1.19 3.18-1.19.64 1.6.24 2.78.12 3.07.74.81 1.19 1.84 1.19 3.11 0 4.45-2.72 5.43-5.3 5.72.42.36.79 1.07.79 2.15v3.19c0 .31.21.67.8.56A11.6 11.6 0 0 0 12 .7Z"/></svg>
              View on GitHub
            </a>
          </div>
        </section>
        <Film source={source} />
      </div>
      <Gallery groups={Object.entries(exampleGroups)} />
      <Install />
    </main>
    <footer className="wrap">
      <Link href="/#top" aria-label="Back to top"><img src={asset('assets/brand/logo-dark.svg')} alt="d6s" width="56" height="34" /></Link>
      <a href="https://github.com/hector-lachambre/d6s">GitHub</a>
      <a href="https://github.com/hector-lachambre/d6s/blob/main/LICENSE">Apache 2.0</a>
      <a href="https://github.com/hector-lachambre/d6s/blob/main/NOTICE">Attributions</a>
    </footer>
  </div>;
}

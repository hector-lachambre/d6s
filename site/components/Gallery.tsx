'use client';

import Link from 'next/link';
import { Moon, Sun } from 'lucide-react';
import { useLayoutEffect, useRef, useState } from 'react';
import DiagramTransition from './DiagramTransition';
import { asset, doc, repo } from '../src/paths.ts';
import { kindIcons } from '../src/kind-icons';
import Source from './Source';
import Copy from './Copy';

import type { Example, DiagramType } from '../src/catalog';

function matches(item: Example & { group?: string }, query: string) {
  return [item.group, item.label, item.kind, item.title, item.reference].join(' ').toLowerCase().includes(query);
}

function sizePreview(img: HTMLImageElement) {
  if (img.naturalWidth) img.closest('figure')?.style.setProperty('--preview-height', 90 * img.naturalHeight / img.naturalWidth + 'vw');
}

function Preview({ item, selector }: { item: Example; selector: React.ReactNode }) {
  const [raw, setRaw] = useState(false);
  const [light, setLight] = useState(false);
  const [zoom, setZoom] = useState<{ x: number; y: number } | null>(null);
  const viewport = useRef<HTMLDivElement>(null);
  const image = useRef<HTMLImageElement>(null);
  const file = 'examples/' + item.file;
  const svg = asset('examples/' + (light ? '' : 'dark/') + item.file + '.svg');
  const theme = light ? 'Dark theme' : 'Light theme';
  useLayoutEffect(() => {
    setZoom(null);
    if (image.current?.complete) sizePreview(image.current);
  }, [item.file]);

  const download = raw ? 'Download source' : 'Download SVG';

  useLayoutEffect(() => {
    if (!zoom || !viewport.current) return;
    const box = viewport.current;
    box.scrollLeft = zoom.x + (box.scrollWidth - box.clientWidth) / 2;
    box.scrollTop = zoom.y + (box.scrollHeight - box.clientHeight) / 2;
  }, [zoom]);

  function toggle(event: React.MouseEvent) {
    if (!viewport.current || !image.current) return;
    if (zoom) return setZoom(null);
    const bounds = viewport.current.getBoundingClientRect();
    const scale = Math.min(bounds.width / image.current.naturalWidth, bounds.height / image.current.naturalHeight);
    setZoom({
      x: event.detail ? (event.clientX - bounds.left - bounds.width / 2) / scale : 0,
      y: event.detail ? (event.clientY - bounds.top - bounds.height / 2) / scale : 0,
    });
  }

  return <>
    <div className="toolbar">
      <div className="switch" role="group" aria-label="Example view">
        <button aria-pressed={!raw} id="rendered" onClick={() => setRaw(false)}>Diagram</button>
        <button aria-pressed={raw} id="raw" onClick={() => { setZoom(null); setRaw(true); }}>Source</button>
      </div>
      {selector}
      {!raw && <button aria-label={theme} title={theme} onClick={() => setLight(!light)}>
        {light ? <Moon /> : <Sun />}
      </button>}
      {raw && <Copy text={item.source} target="example-code" label="Copy example source" />}
      <a id="export" href={raw ? asset(file + '.d6s') : svg} download aria-label={download} title={download}>
        <svg viewBox="0 0 24 24"><use href="#download" /></svg>
      </a>
      <a id="full-size" hidden={raw} href={svg} target="_blank" rel="noopener" aria-label="Open full-size diagram" title="Open full-size diagram">
        <svg viewBox="0 0 24 24"><use href="#expand" /></svg>
      </a>
    </div>
    <div className="viewport" ref={viewport} hidden={raw} data-theme={light ? 'light' : 'dark'}>
      <DiagramTransition name={zoom || raw ? undefined : 'example-' + item.file}>
        <button id="zoom" aria-pressed={!!zoom} aria-label="Zoom diagram" onClick={toggle}>
          <img ref={image} id="example" src={svg} alt={item.title + ' (' + item.label + ')'} loading="lazy"
            onLoad={event => sizePreview(event.currentTarget)} />
        </button>
      </DiagramTransition>
    </div>
    <pre key={file} hidden={!raw} tabIndex={0}><Source id="example-code" text={item.source} /></pre>
    <figcaption>
      <span id="filename">{item.file}.d6s</span>
      <Link prefetch={false} href={'/playground/?example=' + item.file}>Edit</Link>
      <Link id="reference" href={doc(item.reference) + (item.anchor ? '#' + item.anchor : '')}>
        Syntax<svg viewBox="0 0 24 24"><use href="#external" /></svg>
      </Link>
    </figcaption>
  </>;
}

export default function Gallery({ groups }: { groups: [string, DiagramType[]][] }) {
  const examples = groups.flatMap(([, items]) => items);
  const [kind, setKind] = useState('git-graph');
  const [variant, setVariant] = useState(0);
  const [search, setSearch] = useState('');
  const list = useRef<HTMLDivElement>(null);
  const query = search.trim().toLowerCase();
  const current = examples.find(item => item.kind === kind) ?? examples[0];
  const options = [current, ...current.views];
  const visible = examples.filter(item => [item, ...item.views].some(entry => matches(entry, query)));

  function select(item: DiagramType) {
    if (!item) return;
    const entries = [item, ...item.views];
    const exact = entries.findIndex(entry => entry.label.toLowerCase() === query);
    setKind(item.kind);
    setVariant(exact >= 0 ? exact : Math.max(0, entries.findIndex(entry => matches(entry, query))));
  }

  const selector = <select id="variant" value={variant} hidden={options.length === 1} aria-label="Diagram example"
    onChange={event => setVariant(Number(event.target.value))}>
    {options.map((entry, i) => <option key={entry.file} value={i}>{entry.label}</option>)}
  </select>;

  return <section id="examples" aria-labelledby="examples-title">
    <div className="wrap">
      <div className="section-head">
        <h2 id="examples-title">Diagram examples</h2>
        <a href={repo + '/tree/main/examples'}>All examples on GitHub<svg viewBox="0 0 24 24"><use href="#external" /></svg></a>
      </div>
      <div className="gallery">
        <div className="browser">
          <input id="find-kind" type="search" placeholder="Find a diagram" aria-label="Search diagram types" aria-controls="kind-list"
            value={search} onChange={event => { setSearch(event.target.value); list.current!.scrollTop = 0; }}
            onKeyDown={event => { if (event.key === 'Enter') select(visible[0]); }} />
          <div className="kinds" id="kind-list" ref={list} role="group" aria-label="Diagram type">
            {groups.map(([group, items]) => <div key={group} hidden={!items.some(item => visible.includes(item))}>
              <h3>{group}</h3>
              {items.map(item => <button key={item.kind} aria-pressed={kind === item.kind}
                hidden={!visible.includes(item)} onClick={() => select(item)}>
                <svg viewBox="0 0 24 24" aria-hidden="true"><path d={kindIcons[item.kind]} /></svg>{item.label}
              </button>)}
            </div>)}
          </div>
          <p id="no-results" role="status" hidden={!!visible.length}>No matching diagrams.</p>
        </div>
        <select id="kind" aria-label="Diagram type" value={kind} onChange={event => select(examples[event.target.selectedIndex])}>
          {groups.map(([group, items]) => <optgroup key={group} label={group}>
            {items.map(item => <option key={item.kind} value={item.kind}>{item.label}</option>)}
          </optgroup>)}
        </select>
        <figure><Preview item={options[variant]} selector={selector} /></figure>
      </div>
    </div>
  </section>;
}

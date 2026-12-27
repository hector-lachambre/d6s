'use client';

import Link from 'next/link';
import { useState, useRef } from 'react';
import DiagramTransition from './DiagramTransition';
import { asset } from '../src/paths.ts';

export default function Diagram({ file, alt }: { file: string; alt: string }) {
  const [light, setLight] = useState(false);
  const [actual, setActual] = useState(false);
  const dialog = useRef<HTMLDialogElement>(null);
  const src = asset('examples/' + (light ? '' : 'dark/') + file + '.svg');

  function expand(event: React.MouseEvent) {
    if (event.ctrlKey || event.metaKey || event.shiftKey) return;
    event.preventDefault();
    dialog.current?.showModal();
  }

  return <>
    <figure className={light ? 'light' : undefined}>
      <DiagramTransition name={'example-' + file}>
        <a className="drawing" href={src} onClick={expand} aria-label={'Expand diagram: ' + alt}>
          <img src={src} alt={alt} />
        </a>
      </DiagramTransition>
      <figcaption>
        <button type="button" className="theme" onClick={() => setLight(!light)}>{light ? 'Dark theme' : 'Light theme'}</button>
        <Link prefetch={false} href={'/playground/?example=' + file}>Edit</Link>
        <a href={asset('examples/' + file + '.d6s')} download>.d6s</a>
        <a href={src} className="svg" download>SVG</a>
        <a href={src} className="expand" onClick={expand}>Expand ↗</a>
      </figcaption>
    </figure>
    <dialog ref={dialog} className="zoom" aria-label="Diagram preview" onClose={() => setActual(false)}
      onClick={event => { if (event.target === dialog.current) dialog.current?.close(); }}>
      <form method="dialog">
        <button type="button" onClick={() => setActual(!actual)}>{actual ? 'Fit to window' : 'Actual size'}</button>
        <button>Close</button>
      </form>
      <img alt={alt} src={src} className={actual ? 'actual' : undefined} onClick={() => setActual(!actual)} />
    </dialog>
  </>;
}

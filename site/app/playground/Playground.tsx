'use client';

import Link from 'next/link';
import { useSearchParams } from 'next/navigation';
import { useCallback, useEffect, useRef, useState, useSyncExternalStore } from 'react';
import { BookOpen, Link2, X } from 'lucide-react';
import Wordmark from '../../components/Wordmark';
import { doc } from '../../src/paths';
import { createCompiler, maxLength, type Compiler } from './compiler';
import SourcePane from './SourcePane';
import Examples from './Examples';
import Export from './Export';
import Preview from './Preview';
import { type DocumentState, type Sample, saveDraft, shareLink } from './documents';
import type { ThemeChoice } from '../../worker/protocol';
import { useDrawing } from './useDrawing';
import { useDocuments } from './useDocuments';

function Divider({ width, setWidth }: { width: number; setWidth: (value: number) => void }) {
  const clamp = (value: number) => Math.max(28, Math.min(68, value));
  return <div className="divider" tabIndex={0} role="separator" aria-label="Editor width"
    aria-orientation="vertical" aria-valuenow={width} aria-valuemin={28} aria-valuemax={68}
    onDoubleClick={() => setWidth(42)}
    onKeyDown={event => {
      if (event.key === 'ArrowLeft') setWidth(clamp(width - 2));
      if (event.key === 'ArrowRight') setWidth(clamp(width + 2));
    }}
    onPointerDown={event => event.currentTarget.setPointerCapture(event.pointerId)}
    onPointerMove={event => {
      if (event.currentTarget.hasPointerCapture(event.pointerId)) setWidth(clamp(Math.round(event.clientX / innerWidth * 100)));
    }} />;
}

interface WorkspaceProps {
  samples: Sample[];
  active: DocumentState;
  compiler: Compiler;
  select: (sample: Sample, theme: ThemeChoice) => void;
  open: (filename: string, source: string) => void;
}

function Workspace({ samples, active, compiler, select, open }: WorkspaceProps) {
  const { sample, shared } = active;
  const [source, setSource] = useState(active.initial);
  const [theme, setTheme] = useState(active.theme);
  const example = useSearchParams().get('example');
  const preview = active.initial === sample.source && active.theme === 'dark' ? sample.preview : undefined;
  const original = source === sample.source && theme === 'dark';
  const transition = example ? 'example-' + sample.file : 'film';
  const filename = shared ? 'shared' : sample.name || sample.file;
  const [width, setWidth] = useState(42);
  const [expanded, setExpanded] = useState(false);
  const [notice, setNotice] = useState('');
  const { drawing, busy, error, messages, retry } = useDrawing(compiler, source, theme, sample);
  const fallback = useRef<HTMLDialogElement>(null);
  const timer = useRef<ReturnType<typeof setTimeout> | undefined>(undefined);

  useEffect(() => () => clearTimeout(timer.current), []);

  useEffect(() => {
    function close(event: KeyboardEvent) {
      if (event.key === 'Escape' && !event.defaultPrevented && !document.querySelector('dialog[open], :popover-open')) setExpanded(false);
    }
    window.addEventListener('keydown', close);
    return () => window.removeEventListener('keydown', close);
  }, []);

  const change = useCallback((text: string) => {
    setSource(text);
    saveDraft(active, text);
  }, [active]);

  function notify(message: string) {
    clearTimeout(timer.current);
    setNotice(message);
    timer.current = setTimeout(() => setNotice(''), 2600);
  }

  async function copy(value: string, message: string) {
    try {
      await navigator.clipboard.writeText(value);
      notify(message);
    } catch {
      const field = fallback.current?.querySelector('textarea');
      if (!field) return;
      field.value = value;
      fallback.current?.showModal();
      field.select();
    }
  }

  function share() {
    copy(shareLink(sample, source, theme), 'Link copied. Anyone with the link can read this source.');
  }

  return <div className="playground" data-expanded={expanded}>
    <header>
      <Wordmark />
      <h1 className="section-title">Playground</h1>
      <Examples samples={samples} current={sample} onSelect={item => select(item, theme)} />
      <nav aria-label="Playground">
        <Link href={doc()} aria-label="Docs" title="Documentation"><BookOpen /><span>Docs</span></Link>
        <button onClick={share} disabled={source.length > maxLength} aria-label="Copy share link"
          title="Copy a link containing the full source"><Link2 /><span>Share</span></button>
        <Export file={filename} source={source} svg={busy || error ? undefined : drawing?.svg} notify={notify} />
      </nav>
    </header>
    <main style={{ '--width': width + '%' } as React.CSSProperties}>
      <SourcePane active={active} samples={samples} compiler={compiler} source={source} filename={filename}
        onChange={change} open={open} notify={notify} copy={() => copy(source, 'Source copied')}
        error={!!error} messages={messages} retry={retry} />
      <Divider width={width} setWidth={setWidth} />
      <Preview preview={preview} transition={original ? transition : undefined}
        drawing={drawing} busy={busy} error={!!error} theme={theme} setTheme={setTheme} expanded={expanded} setExpanded={setExpanded} />
    </main>
    <div role="status" className="toast">{notice}</div>
    <dialog ref={fallback} className="manual-copy" aria-label="Copy to clipboard">
      <button aria-label="Close" onClick={() => fallback.current?.close()}><X /></button>
      <textarea aria-label="Text to copy" readOnly />
    </dialog>
  </div>;
}

function Documents({ samples }: { samples: Sample[] }) {
  const [compiler] = useState(createCompiler);
  useEffect(() => () => compiler.stop(), [compiler]);

  const { active, files, select, open } = useDocuments(samples);
  const key = active.shared ? 'shared:' + active.theme + ':' + active.initial : active.sample.file;
  return <Workspace key={key} active={active} compiler={compiler} samples={[...files, ...samples]}
    select={select} open={open} />;
}

// Only the browser has the URL fragment and session drafts. Hydrate the static
// shell on a direct visit, but render the editor immediately on a client navigation.
const subscribe = () => () => {};

export default function Playground({ samples }: { samples: Sample[] }) {
  const ready = useSyncExternalStore(subscribe, () => true, () => false);
  if (ready) return <Documents samples={samples} />;
  return <div className="playground">
    <header><Wordmark /><h1 className="section-title">Playground</h1></header>
    <main className="loading" aria-busy="true"><p role="status">Loading playground…</p></main>
  </div>;
}

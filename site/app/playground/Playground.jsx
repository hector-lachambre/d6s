'use client';

import Link from 'next/link';
import { useCallback, useEffect, useRef, useState } from 'react';
import { BookOpen, Copy, FileCode2, FolderOpen, Link2, RotateCcw, TriangleAlert, X } from 'lucide-react';
import { asset, doc } from '../../src/paths.mjs';
import { createCompiler, maxLength } from './compiler';
import Editor from './Editor';
import Examples from './Examples';
import Export from './Export';
import Preview from './Preview';

function draft(sample) {
  try {
    return sessionStorage.getItem('d6s:' + sample.file) ?? sample.source;
  } catch {
    return sample.source;
  }
}

// Each import gets a separate draft, even if two files have the same name.
function imports() {
  try {
    return Object.keys(sessionStorage).filter(key => key.startsWith('d6s:import:'))
      .sort().reverse().map(key => JSON.parse(sessionStorage.getItem(key)));
  } catch {
    return [];
  }
}

function openLocation(samples) {
  const url = new URL(location.href);
  const file = url.searchParams.get('example');
  const sample = samples.find(item => item.file === file) || samples[0];
  const hash = new URLSearchParams(url.hash.slice(1));
  const shared = hash.get('code');
  return {
    sample,
    initial: shared ?? draft(sample),
    shared: shared !== null,
    theme: ['light', 'source'].includes(hash.get('theme')) ? hash.get('theme') : sample.local ? 'source' : 'dark',
  };
}

function background(svg) {
  return svg.includes('<rect width="100%" height="100%" fill="#FFFFFF"/>') ? 'light' : 'dark';
}

function useDrawing(compiler, source, theme, original) {
  const lock = useRef(original.lock);
  const [attempt, setAttempt] = useState(0);
  const first = useRef(true);
  const [output, setOutput] = useState({});
  const busy = output.source !== source || output.theme !== theme || output.attempt !== attempt;

  useEffect(() => {
    let cancelled = false;
    const timeout = setTimeout(async () => {
      first.current = false;
      if (source === original.source) lock.current = original.lock;
      const result = await compiler.render(source, theme === 'source' ? null : theme, lock.current);
      if (cancelled || !result) return;
      if (result.lock) lock.current = result.lock;
      setOutput(previous => ({
        source, theme, attempt, error: result.error, warnings: result.warnings,
        svg: result.svg || previous.svg,
        canvasTheme: result.svg ? background(result.svg) : previous.canvasTheme,
      }));
    }, first.current ? 0 : 180);
    return () => {
      cancelled = true;
      clearTimeout(timeout);
    };
  }, [compiler, source, theme, attempt, original]);

  return {
    busy, svg: output.svg, canvasTheme: output.canvasTheme ?? theme,
    error: !busy && output.error, warnings: !busy && output.warnings,
    retry: () => setAttempt(n => n + 1),
  };
}

function Divider({ width, setWidth }) {
  const clamp = value => Math.max(28, Math.min(68, value));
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

function Workspace({ samples, active, compiler, select, open }) {
  const { sample, initial, shared } = active;
  const [source, setSource] = useState(initial);
  const [theme, setTheme] = useState(active.theme);
  const filename = shared ? 'shared' : sample.name || sample.file;
  const [width, setWidth] = useState(42);
  const [expanded, setExpanded] = useState(false);
  const [cursor, setCursor] = useState({ line: 1, column: 1 });
  const [notice, setNotice] = useState('');
  const { svg, busy, error, warnings, retry, canvasTheme } = useDrawing(compiler, source, theme, sample);
  const editor = useRef(null);
  const fileInput = useRef(null);
  const fallback = useRef(null);
  const timer = useRef(null);

  useEffect(() => () => clearTimeout(timer.current), []);

  useEffect(() => {
    function close(event) {
      if (event.key === 'Escape' && !event.defaultPrevented && !document.querySelector('dialog[open], :popover-open')) setExpanded(false);
    }
    window.addEventListener('keydown', close);
    return () => window.removeEventListener('keydown', close);
  }, []);

  const change = useCallback(text => {
    setSource(text);
    if (shared || text.length > maxLength) return;
    try {
      const key = 'd6s:' + sample.file;
      if (text === sample.source) sessionStorage.removeItem(key);
      else sessionStorage.setItem(key, text);
    } catch { /* Storage can be disabled. Editing still works. */ }
  }, [sample, shared]);

  function notify(message) {
    clearTimeout(timer.current);
    setNotice(message);
    timer.current = setTimeout(() => setNotice(''), 2600);
  }

  async function copy(value, message) {
    try {
      await navigator.clipboard.writeText(value);
      notify(message);
    } catch {
      const field = fallback.current.querySelector('textarea');
      field.value = value;
      fallback.current.showModal();
      field.select();
    }
  }

  function share() {
    const url = new URL(location.href);
    if (sample.local) url.searchParams.delete('example');
    url.hash = new URLSearchParams({ code: source, theme }).toString();
    copy(url.href, 'Link copied. Anyone with the link can read this source.');
  }

  async function openFile(event) {
    const file = event.target.files[0];
    event.target.value = '';
    if (!file) return;
    try {
      if (file.size > maxLength * 4) return notify('File too large for the playground.');
      const text = await file.text();
      if (text.length > maxLength) return notify('File too large for the playground.');
      if (editor.current) open(file.name, text.replaceAll('\r\n', '\n'));
    } catch {
      notify('Could not read the file.');
    }
  }

  const kind = source.match(/^[\w-]+/m)?.[0];
  const reference = samples.find(entry => !entry.local && entry.kind === kind);
  const messages = error ? [error] : warnings || [];
  const reset = sample.local ? 'Reset to opened file' : 'Reset to original example';
  return <div className="playground" data-expanded={expanded}>
    <header>
      <Link href="/" aria-label="d6s home"><img src={asset('assets/brand/logo-dark.svg')} width="58" height="34" alt="d6s" /></Link>
      <h1>Playground</h1>
      <Examples samples={samples} current={sample} onSelect={item => select(item, theme)} />
      <nav aria-label="Playground">
        <Link href={doc()} aria-label="Docs" title="Documentation"><BookOpen /><span>Docs</span></Link>
        <button onClick={share} disabled={source.length > maxLength} aria-label="Copy share link"
          title="Copy a link containing the full source"><Link2 /><span>Share</span></button>
        <Export file={filename} source={source} svg={!busy && !error && svg} notify={notify} />
      </nav>
    </header>
    <main style={{ '--width': width + '%' }}>
      <section className="editor-pane" aria-label="Editor">
        <div className="pane-bar">
          <h2><FileCode2 /><span>{filename}.d6s</span>{source !== sample.source && <i title="Edited" />}</h2>
          <input type="file" accept=".d6s,text/plain" ref={fileInput} hidden onChange={openFile} />
          <button title="Open a local file" aria-label="Open a local file" onClick={() => fileInput.current.click()}><FolderOpen /></button>
          <button title="Copy source" aria-label="Copy source" onClick={() => copy(source, 'Source copied')}><Copy /></button>
          <button title={reset} aria-label={reset} disabled={source === sample.source}
            onClick={() => editor.current.replace(sample.source)}><RotateCcw /></button>
        </div>
        <Editor ref={editor} initial={initial} compiler={compiler} onChange={change} onCursor={setCursor} />
        {messages.length > 0 && <div className="diagnostics" data-error={!!error} role="alert">
          {messages.map((item, index) => <button key={index} onClick={() => item.line ? editor.current.jump(item) : retry()}>
            <TriangleAlert /><span>{item.line && <strong>Line {item.line} · </strong>}{item.message}
              {item.help && <small>{item.help}</small>}{!item.line && <strong> Retry</strong>}</span>
          </button>)}
        </div>}
        <footer>
          <span>Ln {cursor.line}, Col {cursor.column}</span>
          <Link href={doc(reference ? 'kinds/' + kind : 'language')}><BookOpen />{reference?.label || 'Language'} syntax</Link>
        </footer>
      </section>
      <Divider width={width} setWidth={setWidth} />
      <Preview svg={svg} canvasTheme={canvasTheme} busy={busy} error={error} theme={theme} setTheme={setTheme} expanded={expanded} setExpanded={setExpanded} />
    </main>
    <div role="status" className="toast">{notice}</div>
    <dialog ref={fallback} className="manual-copy" aria-label="Copy to clipboard">
      <button aria-label="Close" onClick={() => fallback.current.close()}><X /></button>
      <textarea aria-label="Text to copy" readOnly />
    </dialog>
  </div>;
}

export default function Playground({ samples }) {
  const [active, setActive] = useState(null);
  const [files, setFiles] = useState([]);
  const [compiler] = useState(createCompiler);
  useEffect(() => () => compiler.stop(), [compiler]);

  useEffect(() => {
    const read = () => {
      const local = imports();
      setFiles(local);
      setActive(openLocation([...samples, ...local]));
    };
    read();
    window.addEventListener('hashchange', read);
    window.addEventListener('popstate', read);
    return () => {
      window.removeEventListener('hashchange', read);
      window.removeEventListener('popstate', read);
    };
  }, [samples]);

  function select(sample, theme) {
    if (sample === active.sample && !active.shared) return;
    const url = new URL(location.href);
    url.searchParams.set('example', sample.file);
    url.hash = '';
    history.replaceState(null, '', url);
    setActive({ sample, initial: draft(sample), theme: sample.local ? 'source' : theme });
  }

  function open(filename, source) {
    const file = {
      local: true, file: 'local-' + Date.now().toString(36), name: filename.replace(/\.d6s$/i, ''), source,
      title: filename, label: 'Local file', kind: source.match(/^[\w-]+/m)?.[0],
    };
    try {
      sessionStorage.setItem('d6s:import:' + file.file, JSON.stringify(file));
    } catch { /* The file is still available in memory. */ }
    setFiles(previous => [file, ...previous]);
    select(file, 'source');
  }

  if (!active) return <div className="playground" aria-busy="true">Loading playground…</div>;
  const key = active.shared ? 'shared:' + active.theme + ':' + active.initial : active.sample.file;
  return <Workspace key={key} active={active} compiler={compiler} samples={[...files, ...samples]}
    select={select} open={open} />;
}

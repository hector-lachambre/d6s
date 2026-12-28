import { useCallback, useEffect, useLayoutEffect, useRef, useState } from 'react';
import { CodeXml, Maximize, Minimize, Minus, Moon, MousePointerClick, Plus, Scan, Sun } from 'lucide-react';
import DiagramTransition from '../../components/DiagramTransition';
import type { Drawing, ThemeChoice } from '../../worker/protocol';

const fit = { zoom: 1, x: 0, y: 0 };

interface CanvasProps {
  svg?: string;
  preview?: string;
  transition?: string;
}

type KeyHandler = (event: KeyboardEvent) => void;

// Keep the iframe mounted across zoom changes so its current fragment stays selected.
// Scrolling the container leaves clicks and touch gestures available to SVG links.
function InteractiveCanvas({ url, zoom, onKeyDown }: { url?: string; zoom: number; onKeyDown: KeyHandler }) {
  const viewport = useRef<HTMLDivElement>(null);
  const previous = useRef(zoom);

  useLayoutEffect(() => {
    const element = viewport.current!;
    const ratio = zoom / previous.current;
    previous.current = zoom;
    // Read the centre before shrinking the frame clamps the old scroll offsets.
    const x = (element.scrollLeft + element.clientWidth / 2) * ratio;
    const y = (element.scrollTop + element.clientHeight / 2) * ratio;
    element.style.setProperty('--extent', zoom * 100 + '%');
    element.scrollTo(x - element.clientWidth / 2, y - element.clientHeight / 2);
  }, [zoom]);

  // Fragment navigation in a blob URL needs its original origin. Scripts stay disabled.
  return <div ref={viewport} className="interactive-viewport">
    <iframe key={url} className="interactive-preview" title="Interactive diagram" src={url}
      onLoad={event => event.currentTarget.contentDocument?.addEventListener('keydown', onKeyDown)}
      sandbox="allow-same-origin allow-popups allow-popups-to-escape-sandbox" />
  </div>;
}

function Canvas({ svg, preview, transition, interactive, onKeyDown }: CanvasProps & {
  interactive: boolean;
  onKeyDown: KeyHandler;
}) {
  const [url, setUrl] = useState<string>();
  const [view, setView] = useState(fit);
  const drag = useRef<{ x: number; y: number } | null>(null);
  const canvas = useRef<HTMLDivElement>(null);
  const { zoom, x, y } = view;
  const src = url ?? preview;

  useEffect(() => {
    if (!svg) return;
    const next = URL.createObjectURL(new Blob([svg], { type: 'image/svg+xml' }));
    setUrl(next);
    return () => URL.revokeObjectURL(next);
  }, [svg]);

  const minimum = interactive ? 1 : 0.5;

  function scale(factor: number, dx = 0, dy = 0) {
    setView(current => {
      const zoom = Math.max(minimum, Math.min(6, current.zoom * factor));
      const ratio = zoom / current.zoom;
      return {
        zoom,
        x: zoom <= 1 ? 0 : dx + (current.x - dx) * ratio,
        y: zoom <= 1 ? 0 : dy + (current.y - dy) * ratio,
      };
    });
  }

  useEffect(() => {
    if (interactive) return;
    const element = canvas.current!;
    function wheel(event: WheelEvent) {
      event.preventDefault();
      const bounds = element.getBoundingClientRect();
      scale(Math.exp(-event.deltaY * 0.002),
        event.clientX - bounds.left - bounds.width / 2, event.clientY - bounds.top - bounds.height / 2);
    }
    element.addEventListener('wheel', wheel, { passive: false });
    return () => element.removeEventListener('wheel', wheel);
  }, [interactive]);

  const controls = (
    <div className="zoom-controls">
      <button title="Zoom out" aria-label="Zoom out" disabled={zoom <= minimum} onClick={() => scale(0.8)}><Minus /></button>
      <output aria-label="Zoom">{Math.round(zoom * 100)}%</output>
      <button title="Zoom in" aria-label="Zoom in" disabled={zoom >= 6} onClick={() => scale(1.25)}><Plus /></button>
      <button title="Fit diagram" aria-label="Fit diagram" onClick={() => setView(fit)}><Scan /></button>
    </div>
  );
  if (interactive) {
    return <>
      <InteractiveCanvas url={url} zoom={zoom} onKeyDown={onKeyDown} />
      {controls}
    </>;
  }

  return <>
    <div className="canvas" ref={canvas} data-pan={zoom > 1}
      onDoubleClick={() => setView(zoom === 1 ? { ...fit, zoom: 2 } : fit)}
      onPointerDown={event => {
        if (zoom <= 1 || event.button !== 0) return;
        event.currentTarget.setPointerCapture(event.pointerId);
        drag.current = { x: event.clientX - x, y: event.clientY - y };
      }}
      onPointerMove={event => {
        if (drag.current && event.currentTarget.hasPointerCapture(event.pointerId)) {
          setView({ zoom, x: event.clientX - drag.current.x, y: event.clientY - drag.current.y });
        }
      }}
      onLostPointerCapture={() => { drag.current = null; }}>
      {src && <DiagramTransition name={zoom === 1 ? transition : undefined}>
        <img alt="Compiled diagram" draggable={false} src={src}
          style={{ transform: `translate(${x}px, ${y}px) scale(${zoom})` }} />
      </DiagramTransition>}
    </div>
    {controls}
  </>;
}

interface PreviewProps extends Omit<CanvasProps, 'svg'> {
  drawing?: Drawing;
  explore: boolean;
  setExplore: (enabled: boolean) => void;
  busy: boolean;
  error: boolean;
  theme: ThemeChoice;
  setTheme: (theme: ThemeChoice) => void;
  expanded: boolean;
  setExpanded: (expanded: boolean) => void;
}

export default function Preview({
  drawing, preview, transition, busy, error, theme, setTheme, expanded, setExpanded, explore, setExplore,
}: PreviewProps) {
  // Keyboard events inside an SVG document do not bubble to the parent window.
  const close = useCallback((event: KeyboardEvent) => {
    if (event.key === 'Escape' && !event.defaultPrevented && !document.querySelector('dialog[open], :popover-open')) {
      setExpanded(false);
    }
  }, [setExpanded]);

  useEffect(() => {
    window.addEventListener('keydown', close);
    return () => window.removeEventListener('keydown', close);
  }, [close]);

  const active = explore ? drawing?.interactive : null;
  const interactive = !!active;
  const svg = active ?? drawing?.svg;
  // Until the first successful compilation, the original is also the last valid preview.
  const hasPreview = Boolean(svg || preview);
  const toggle = expanded ? 'Exit full screen' : 'Full screen';
  return <section className="preview" aria-label="Preview" aria-busy={busy}>
    <div className="pane-bar">
      <h2>Preview</h2>
      <span className="compile-state" role="status" data-state={busy ? 'busy' : error ? 'error' : 'ready'}>
        {busy ? 'Compiling' : error ? (hasPreview ? 'Last valid preview' : 'Error') : 'Live'}
      </span>
      {drawing?.interactive && <button className="explore" aria-label="Interactive preview"
        title="Interactive preview. Select a node or link, then use Clear selection or click the background."
        aria-pressed={interactive} onClick={() => setExplore(!explore)}><MousePointerClick /></button>}
      <div className="theme-switch">
        <button title="Use theme from source" aria-label="Use theme from source" aria-pressed={theme === 'source'} onClick={() => setTheme('source')}><CodeXml /></button>
        <button title="Light theme" aria-label="Light theme" aria-pressed={theme === 'light'} onClick={() => setTheme('light')}><Sun /></button>
        <button title="Dark theme" aria-label="Dark theme" aria-pressed={theme === 'dark'} onClick={() => setTheme('dark')}><Moon /></button>
      </div>
      <button title={toggle} aria-label={toggle} onClick={() => setExpanded(!expanded)}>
        {expanded ? <Minimize /> : <Maximize />}
      </button>
    </div>
    <div className="drawing-area" data-theme={drawing?.theme ?? (preview ? 'dark' : theme)} style={{ backgroundColor: drawing?.canvas }}>
      {hasPreview
        ? <Canvas key={String(interactive)} interactive={interactive} onKeyDown={close} svg={svg} preview={preview} transition={transition} />
        : <p>{busy ? 'Compiling diagram…' : 'Fix the error to see your diagram.'}</p>}
    </div>
  </section>;
}

import { useEffect, useRef, useState } from 'react';
import { CodeXml, Maximize, Minimize, Minus, Moon, Plus, Scan, Sun } from 'lucide-react';

const fit = { zoom: 1, x: 0, y: 0 };

function Canvas({ svg }) {
  const [url, setUrl] = useState();
  const [view, setView] = useState(fit);
  const drag = useRef(null);
  const canvas = useRef(null);
  const { zoom, x, y } = view;

  useEffect(() => {
    // Only the preview has a transparent background. Keep the original SVG for export.
    const content = svg.replace(/<rect width="100%" height="100%" fill="#[\da-f]+"\/>/i, '');
    const next = URL.createObjectURL(new Blob([content], { type: 'image/svg+xml' }));
    setUrl(next);
    return () => URL.revokeObjectURL(next);
  }, [svg]);

  function scale(factor, dx = 0, dy = 0) {
    setView(current => {
      const zoom = Math.max(0.5, Math.min(6, current.zoom * factor));
      const ratio = zoom / current.zoom;
      return {
        zoom,
        x: zoom <= 1 ? 0 : dx + (current.x - dx) * ratio,
        y: zoom <= 1 ? 0 : dy + (current.y - dy) * ratio,
      };
    });
  }

  useEffect(() => {
    const element = canvas.current;
    function wheel(event) {
      event.preventDefault();
      const bounds = element.getBoundingClientRect();
      scale(Math.exp(-event.deltaY * 0.002),
        event.clientX - bounds.left - bounds.width / 2, event.clientY - bounds.top - bounds.height / 2);
    }
    element.addEventListener('wheel', wheel, { passive: false });
    return () => element.removeEventListener('wheel', wheel);
  }, []);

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
      {url && <img alt="Compiled diagram" draggable={false} src={url}
        style={{ transform: `translate(${x}px, ${y}px) scale(${zoom})` }} />}
    </div>
    <div className="zoom-controls">
      <button title="Zoom out" aria-label="Zoom out" disabled={zoom <= 0.5} onClick={() => scale(0.8)}><Minus /></button>
      <output aria-label="Zoom">{Math.round(zoom * 100)}%</output>
      <button title="Zoom in" aria-label="Zoom in" disabled={zoom >= 6} onClick={() => scale(1.25)}><Plus /></button>
      <button title="Fit diagram" aria-label="Fit diagram" onClick={() => setView(fit)}><Scan /></button>
    </div>
  </>;
}

export default function Preview({ svg, busy, error, theme, setTheme, expanded, setExpanded, canvasTheme }) {
  const toggle = expanded ? 'Exit full screen' : 'Full screen';
  return <section className="preview" aria-label="Preview" aria-busy={busy}>
    <div className="pane-bar">
      <h2>Preview</h2>
      <span className="compile-state" role="status" data-state={busy ? 'busy' : error ? 'error' : 'ready'}>
        {busy ? 'Compiling' : error ? (svg ? 'Last valid preview' : 'Error') : 'Live'}
      </span>
      <div className="theme-switch">
        <button title="Use theme from source" aria-label="Use theme from source" aria-pressed={theme === 'source'} onClick={() => setTheme('source')}><CodeXml /></button>
        <button title="Light theme" aria-label="Light theme" aria-pressed={theme === 'light'} onClick={() => setTheme('light')}><Sun /></button>
        <button title="Dark theme" aria-label="Dark theme" aria-pressed={theme === 'dark'} onClick={() => setTheme('dark')}><Moon /></button>
      </div>
      <button title={toggle} aria-label={toggle} onClick={() => setExpanded(!expanded)}>
        {expanded ? <Minimize /> : <Maximize />}
      </button>
    </div>
    <div className="drawing-area" data-theme={canvasTheme}>
      {svg ? <Canvas svg={svg} /> : <p>{busy ? 'Compiling diagram…' : 'Fix the error to see your diagram.'}</p>}
    </div>
  </section>;
}

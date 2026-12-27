'use client';

import { useLayoutEffect, useRef } from 'react';
import { drawContours, sampleTerrain, type Terrain } from '../src/terrain';
import type { attach } from '../src/contours';

export default function Contours() {
  const background = useRef<HTMLDivElement>(null);
  const terrain = useRef<HTMLCanvasElement>(null);
  const surface = useRef<HTMLCanvasElement>(null);

  useLayoutEffect(() => {
    const layer = background.current!;
    const canvas = terrain.current!;
    const overlay = surface.current!;
    const examples = document.getElementById('examples')!;
    const install = document.getElementById('install')!;
    const motion = matchMedia('(prefers-reduced-motion: reduce)');
    let field: Terrain | undefined;
    let interaction: ReturnType<typeof attach> | undefined;
    let disposed = false;
    let loading = false;
    let last: PointerEvent;

    const observer = new ResizeObserver(() => {
      const { width, height } = layer.getBoundingClientRect();
      const fold = examples.offsetTop;
      const installTop = install.offsetTop;
      if (!width || !height || !fold) return;
      layer.style.setProperty('--fold', fold + 'px');
      layer.style.setProperty('--install', installTop + 'px');
      field = sampleTerrain(width, height, fold, installTop);
      drawContours(canvas, field);
      interaction?.resize(field);
    });
    observer.observe(layer);
    observer.observe(examples);

    async function start(event: PointerEvent) {
      if (!field || event.pointerType === 'touch' || motion.matches) return;
      last = event;
      if (loading) return;
      loading = true;
      try {
        const { attach } = await import('../src/contours');
        if (disposed) return;
        const context = overlay.getContext('webgl2', { alpha: true, premultipliedAlpha: false });
        if (context) interaction = attach(overlay, context, field, motion, last);
      } catch (error) {
        console.warn('Using static contours', error);
      } finally {
        window.removeEventListener('pointermove', start);
      }
    }

    window.addEventListener('pointermove', start, { passive: true });
    return () => {
      disposed = true;
      observer.disconnect();
      window.removeEventListener('pointermove', start);
      interaction?.dispose();
    };
  }, []);

  return <div className="topography" ref={background} aria-hidden="true">
    <div className="relief">
      <canvas className="contours" ref={terrain} />
      <canvas className="contours interactive" ref={surface} />
    </div>
  </div>;
}

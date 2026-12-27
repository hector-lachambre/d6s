'use client';

import { useEffect, useLayoutEffect, useRef } from 'react';

function elevation(x: number, y: number) {
  const u = x + .036 * Math.sin(11 * y + 3 * x) + .018 * Math.sin(21 * x + 7 * y);
  const v = y + .064 * Math.sin(10 * x + 2 * y) + .019 * Math.cos(24 * x - 9 * y);
  const peak = (cx: number, cy: number, w: number, h: number) => Math.exp(-(((u - cx) / w) ** 2 + ((v - cy) / h) ** 2));
  return peak(.065, 1.09, .43, .32) + .51 * peak(.34, .94, .22, .21)
    + .87 * peak(1.05, .18, .24, .45) + .36 * peak(.8, 1, .52, .17)
    + .31 * peak(-.04, -.12, .41, .32);
}

// Sample a height field in page coordinates. Each row of the mesh is used
// twice, so even on a large display only two rows need to stay in memory.
function drawContours(canvas: HTMLCanvasElement) {
  const { offsetWidth: width, offsetHeight: height } = canvas;
  if (!width || !height) return;
  const scale = Math.min(devicePixelRatio, 2, Math.sqrt(3200000 / (width * height)));
  canvas.width = width * scale;
  canvas.height = height * scale;
  const ctx = canvas.getContext('2d');
  if (!ctx) return;
  ctx.scale(scale, scale);

  const size = 5;
  const columns = Math.ceil(width / size);
  const levels = contourLevels(width);
  const paths = Array.from({ length: 2 * levels }, () => new Path2D());
  let above = new Float32Array(columns + 1);
  let below = new Float32Array(columns + 1);
  for (let y = 0; y < height + size; y += size) {
    for (let i = 0; i <= columns; i++) {
      const x = i * size;
      below[i] = elevation(x / width, y / height) * levels;
      if (!i || !y) continue;
      const a = above[i - 1], b = above[i], c = below[i], d = below[i - 1];
      const max = Math.max(a, b, c, d);
      for (let k = Math.floor(Math.min(a, b, c, d)) + 1; k <= max; k++) {
        const path = paths[k];
        let first = true;
        function crossing(u: number, v: number) {
          if (first) path.moveTo(x + size * (u - 1), y + size * (v - 1));
          else path.lineTo(x + size * (u - 1), y + size * (v - 1));
          first = !first;
        }
        if ((a < k) !== (b < k)) crossing((k - a) / (b - a), 0);
        if ((b < k) !== (c < k)) crossing(1, (k - b) / (c - b));
        if ((c < k) !== (d < k)) crossing((k - d) / (c - d), 1);
        if ((d < k) !== (a < k)) crossing(0, (k - a) / (d - a));
      }
    }
    [above, below] = [below, above];
  }

  ctx.lineCap = 'round';
  paths.forEach((path, i) => {
    ctx.globalAlpha = Math.min(1, i / levels) ** .85;
    ctx.strokeStyle = i % 5 === 0 ? '#3d9bff' : '#1864d1';
    ctx.lineWidth = i % 5 === 0 ? 1.15 : .85;
    ctx.stroke(path);
  });
}
function contourLevels(width: number) {
  return Math.min(42, Math.max(1, Math.round(width / 36)));
}

export default function Contours({ interactive = false }: { interactive?: boolean }) {
  const terrain = useRef<HTMLCanvasElement>(null);
  const surface = useRef<HTMLCanvasElement>(null);

  useLayoutEffect(() => {
    const canvas = terrain.current!;
    const observer = new ResizeObserver(() => drawContours(canvas));
    observer.observe(canvas);
    return () => observer.disconnect();
  }, []);

  useEffect(() => {
    if (!interactive) return;
    const canvas = terrain.current!;
    const overlay = surface.current!;
    const motion = matchMedia('(prefers-reduced-motion: reduce)');
    let disposed = false;
    let loading = false;
    let last: PointerEvent;
    let detach: (() => void) | undefined;

    async function start(event: PointerEvent) {
      if (event.pointerType === 'touch' || motion.matches || canvas.getBoundingClientRect().bottom < event.clientY) return;
      last = event;
      if (loading) return;
      loading = true;
      try {
        const { attach } = await import('../src/contours');
        if (disposed) return;
        const context = overlay.getContext('webgl2', { alpha: true, premultipliedAlpha: false });
        if (context) detach = attach(overlay, context, elevation, contourLevels, motion, last);
      } catch (error) {
        console.warn('Using static contours', error);
      } finally {
        window.removeEventListener('pointermove', start);
      }
    }

    window.addEventListener('pointermove', start, { passive: true });
    return () => {
      disposed = true;
      window.removeEventListener('pointermove', start);
      detach?.();
    };
  }, [interactive]);

  return <div className="topography" aria-hidden="true">
    <canvas className="contours" ref={terrain} />
    {interactive && <canvas className="contours interactive" ref={surface} />}
  </div>;
}

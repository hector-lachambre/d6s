// The search runs on elapsed time. Even at 30 Hz, every candidate contributes
// to the dotted outlines between refreshes.
function particleTimeline(count) {
  const end = count - 1;
  const times = Array.from({ length: end }, (_, i) => {
    const p = i / (end - 1);
    return 3400 * p + 1300 * p ** 3 + 700 * p ** 18;
  });
  const settle = times.at(-1);
  const duration = settle + 1650;
  times.push(duration);

  function timeAt(position) {
    const frame = Math.min(end, Math.max(0, position * end / 1000));
    const i = Math.min(end - 1, Math.floor(frame));
    return times[i] + (times[i + 1] - times[i]) * (frame - i);
  }

  function positionAt(time) {
    if (time >= duration) return 1000;
    if (time <= 0) return 0;
    const i = times.findIndex((t) => t > time) - 1;
    return (i + (time - times[i]) / (times[i + 1] - times[i])) * 1000 / end;
  }

  return { times, settle, duration, timeAt, positionAt };
}

// Each call handles one block. Compare positions in the same coordinate
// system as the SVG, at the same precision used to paint the dots.
function retainedDots(outline, candidates) {
  const visits = new Map(outline.map(key => [key, []]));
  candidates.forEach((dots, i) => {
    for (const key of dots) visits.get(key)?.push(i);
  });
  const matches = outline.filter(key => visits.get(key).length);
  const count = Math.floor(matches.length / 10);
  const retained = new Map();
  for (let i = 0; i < count; i++) {
    const key = matches[Math.floor((i + .5) * matches.length / count)];
    const hits = visits.get(key);
    // Stagger the lights across real visits, keeping the result seekable.
    const visit = Math.floor(i * hits.length / count);
    retained.set(key, hits[visit]);
  }
  return retained;
}

function createParticles(drawing, frames) {
  const timeline = particleTimeline(frames.length);
  const { times, settle, duration } = timeline;
  const clamp = (x) => Math.min(1, Math.max(0, x));
  const ease = (x) => clamp(x) ** 2 * (3 - 2 * clamp(x));
  const svg = (tag) => document.createElementNS(drawing.namespaceURI, tag);
  const layer = svg('g');
  layer.setAttribute('class', 'particles');
  layer.setAttribute('aria-hidden', 'true');
  drawing.append(layer);

  // Batch dots of the same colour and brightness into a single SVG stroke.
  // Round caps on zero-length segments remain sharp at any zoom level.
  const levels = 9;
  const paths = [];
  const halos = [];
  for (const color of ['var(--dot)', 'var(--dot-link)', 'var(--dot-primary)']) {
    const halo = svg('path');
    halo.setAttribute('stroke', color);
    halo.setAttribute('stroke-width', 16);
    halo.setAttribute('stroke-opacity', .11);
    layer.prepend(halo);
    halos.push(halo);
    for (let i = 1; i <= levels; i++) {
      const path = svg('path');
      path.setAttribute('stroke', color);
      path.setAttribute('stroke-width', 3.1 + i * .4);
      path.setAttribute('stroke-opacity', i / levels);
      layer.append(path);
      paths.push(path);
    }
  }

  // Sample a multiple of ten dots so that one tenth is an integer.
  const cache = new Map();
  function sample(key, shape) {
    if (cache.has(key)) return cache.get(key);
    const length = shape.getTotalLength();
    const count = 10 * Math.max(1, Math.round(length / 110));
    const points = Array.from({ length: count }, (_, i) => shape.getPointAtLength(i * length / count));
    cache.set(key, points);
    return points;
  }
  function rectangle(w, h, r) {
    const turn = `A${r} ${r} 0 0 1 `;
    return route(
      `M${r} 0H${w - r}${turn}${w} ${r}V${h - r}${turn}${w - r} ${h}` +
      `H${r}${turn}0 ${h - r}V${r}${turn}${r} 0Z`
    );
  }
  function route(d) {
    if (cache.has(d)) return cache.get(d);
    const path = svg('path');
    path.setAttribute('d', d);
    return sample(d, path);
  }

  // Only the six framed services have block outlines. Keep their compiler
  // coordinates at 1:1, fitting an oversized layout as a single unit.
  const actors = [...drawing.querySelector('.actors').children];
  const blocks = actors.map((_, i) => i).filter(i => !actors[i].firstElementChild.matches('.glyph'));
  const box = drawing.viewBox.baseVal;
  const offset = drawing.querySelector('.composition').transform.baseVal.getItem(0).matrix;
  const [, , width, height] = frames.at(-1)[1];
  function placement(frame) {
    const boxes = blocks.map(i => frame[2][i]);
    const axis = (i) => [
      Math.min(...boxes.map(b => b[i] - b[i + 2] / 2)),
      Math.max(...boxes.map(b => b[i] + b[i + 2] / 2))
    ];
    const [left, right] = axis(0);
    const [top, bottom] = axis(1);
    const scale = Math.min(1, (box.width - 24) / (right - left), (box.height - 24) / (bottom - top));
    const fit = (center, min, max) => Math.max(min, Math.min(center, max));
    const x = fit(offset.e + (width - frame[1][2] * scale) / 2,
      box.x + 12 - left * scale, box.x + box.width - 12 - right * scale);
    const y = fit(offset.f + (height - frame[1][3] * scale) / 2,
      box.y + 12 - top * scale, box.y + box.height - 12 - bottom * scale);
    return { x, y, scale };
  }

  // Let one candidate stay legible while the others sweep over it.
  const focus = new Set([0]);
  let last = 0;
  for (let i = 1; i < frames.length - 1; i++) {
    if (times[i] - times[last] < (last ? 255 : 86)) continue;
    focus.add(i);
    last = i;
  }

  const placements = frames.map(placement);
  const plans = blocks.map(id => {
    const actor = actors[id];
    const shape = actor.firstElementChild;
    const color = actor.matches('.primary-node') ? 2 : actor.matches('.store, .queue') ? 1 : 0;
    const store = actor.matches('.store');
    const positions = new Map();
    const outlines = frames.map((frame, i) => {
      const [x, y, w, h] = frame[2][id];
      const { x: dx, y: dy, scale } = placements[i];
      const cx = dx + x * scale;
      const cy = dy + y * scale;
      const key = [cx, cy, w, h, scale].join();
      if (positions.has(key)) return positions.get(key);
      const points = store ? sample('store', shape) : rectangle(w, h, shape.rx.baseVal.value);
      const dots = points.map(p => {
        const px = cx + (p.x - (store ? 0 : w / 2)) * scale;
        const py = cy + (p.y - (store ? 0 : h / 2)) * scale;
        return px.toFixed(1) + ' ' + py.toFixed(1);
      });
      positions.set(key, dots);
      return dots;
    });
    const final = outlines.pop();
    const passes = outlines.map((dots, i) => {
      const bright = focus.has(i);
      const phase = (i * .38197 + id * .27) % 1;
      const start = times[i] - (i ? 0 : 210);
      const sweep = bright ? 115 : 180;
      const life = bright ? 440 : 90;
      const keys = bright ? dots : dots.filter((_, j) => (j + i) % 3 === 0);
      const arrivals = keys.map((_, j) => start + ((j / keys.length + phase) % 1) * sweep);
      return { keys, arrivals, start, end: start + sweep + life, life, peak: bright ? .89 : .44 };
    });
    const retained = retainedDots(final, passes.map(pass => pass.keys));
    const anchors = [...retained.keys()].map(key => final.indexOf(key));
    const reveal = final.map((key, j) => {
      const pass = passes[retained.get(key)];
      const fixedAt = pass ? pass.arrivals[pass.keys.indexOf(key)] : Infinity;
      const distance = Math.min(...anchors.map(k => {
        const d = Math.abs(j - k);
        return Math.min(d, final.length - d);
      }));
      const delay = Math.min(distance, 5) * .029 + id * .006;
      return { key, fixedAt, delay };
    });
    return { color, passes, reveal };
  });

  function paint(time) {
    const progress = clamp((time - settle) / (duration - settle));
    drawing.classList.add('tracing');
    drawing.style.setProperty('--outline', ease((progress - .37) / .4));
    drawing.style.setProperty('--details', ease((progress - .52) / .45));
    const strokes = paths.map(() => '');
    function plot(key, color, alpha) {
      const level = Math.round(alpha * levels);
      if (level) strokes[color * levels + level - 1] += 'M' + key + 'h0';
    }

    const search = 1 - ease(progress / .16);
    for (const { color, passes, reveal } of plans) {
      for (const pass of passes) {
        if (time < pass.start || !search) break;
        if (time >= pass.end) continue;
        for (let j = 0; j < pass.keys.length; j++) {
          const t = (time - pass.arrivals[j]) / pass.life;
          if (t <= 0 || t >= 1) continue;
          const alpha = ease(t * 3.6) * ease((1 - t) * 2.1);
          plot(pass.keys[j], color, alpha * pass.peak * search);
        }
      }

      // Each retained dot stays still. Its neighbours light up in both
      // directions along the perimeter before the solid SVG takes over.
      for (const { key, fixedAt, delay } of reveal) {
        const fixed = ease((time - fixedAt) / 80);
        const fill = ease((progress - .15 - delay) / .145);
        const fade = ease((progress - .46 - delay * .4) / .27);
        plot(key, color, Math.max(fixed, fill * .9) * (1 - fade));
      }
    }
    paths.forEach((path, i) => path.setAttribute('d', strokes[i]));
    halos.forEach((halo, i) => halo.setAttribute('d', strokes[(i + 1) * levels - 1]));
  }

  function clear() {
    drawing.classList.remove('tracing');
    drawing.style.removeProperty('--outline');
    drawing.style.removeProperty('--details');
  }
  return { timeline, paint, clear };
}

if (typeof module !== 'undefined') module.exports = { particleTimeline, retainedDots };

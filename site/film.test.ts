import assert from 'node:assert/strict';
import test from 'node:test';
import { readFileSync } from 'node:fs';
import { join } from 'node:path';
import { createRequire } from 'node:module';
import { layoutTimeline } from './src/film/layout-motion.ts';
import { particleTimeline, retainedDots } from './src/film/particles.ts';
import { orderRun, orderHighlights, type Box, type Highlight } from './src/film/order-run.ts';
type Layout = [cost: number, bounds: Box, boxes: Box[], links: string[], ...details: unknown[]];
interface Scene {
  name: string;
  run: Layout[];
  cut: Highlight[];
  count: number;
  edges: [number, number][];
  frameless: number[];
  stores: number[];
}

// These two fixtures also run as standalone scripts in the original design comparison.
type Grid = { cells: { x: number; y: number; id: number }[] };
type Shaft = (progress: number) => string;
type Transition = { from: Grid; to: Grid; outgoing: Shaft[]; incoming: (Shaft | null)[] };
const require = createRequire(import.meta.url);
const { shopRun, shopHighlights }: { shopRun: Layout[]; shopHighlights: Highlight[] } = require('../design/pages/shop-run.js');
const { planFilmMotion }: { planFilmMotion: (frames: Layout[]) => { transitions: Transition[] } } = require('../design/pages/film-motion.js');

// Follow node and link declarations in source order. A link ending at the
// right coordinates on the wrong box must still fail the test.
const orders: Scene = {
  name: 'Order processing',
  run: orderRun,
  cut: orderHighlights,
  count: 275,
  edges: [[0, 1], [1, 2], [2, 3], [2, 4], [4, 5], [4, 6], [5, 7], [6, 8]],
  frameless: [0, 7, 8],
  stores: [3]
};
const comparison: Scene = {
  name: 'Design comparison',
  run: shopRun,
  cut: shopHighlights,
  count: 546,
  edges: [[0, 1], [1, 2], [1, 3], [2, 4], [3, 5]],
  frameless: [],
  stores: [4, 5]
};
const arrow = 11; // The SVG tip is at x=14 with refX=3 (d6s HEAD_NOTCH).

// Invert the horizontal coordinate of the cubic Bézier in #store. Off-center
// arrows meet its curved lid a little below the top of the bounding box.
function lidInset(fraction: number) {
  let low = 0;
  let high = 1;
  for (let i = 0; i < 24; i++) {
    const t = (low + high) / 2;
    if (t * t * (3 - 2 * t) < fraction) low = t;
    else high = t;
  }
  return 18 - 72 * low * (1 - low);
}

function checkPort(
  scene: Scene, id: number, [cx, cy, w, h]: Box, [x, y]: number[], [nextX, nextY]: number[],
  extension: number, message: string,
) {
  const isStore = scene.stores.includes(id);
  const border = scene.frameless.includes(id) ? 0 : 1;
  const dx = Math.sign(nextX - x);
  const dy = Math.sign(nextY - y);
  assert.equal(Math.abs(dx) + Math.abs(dy), 1, message + ' needs an orthogonal end segment');
  // Walk back from the shaft to the outside edge of the node's stroke.
  if (dx) {
    assert.ok(
      Math.abs(x - dx * extension - (cx + dx * (w / 2 + border))) < 1e-6,
      message + ' misses the vertical side'
    );
    assert.ok(Math.abs(y - cy) <= h / 2, message + ' lies outside the height');
  } else {
    // shapes::attach leaves less space below an external with no description.
    const inset = isStore ? lidInset(.5 + (x - cx) / w) : id === 8 && dy === 1 ? 28 : 0;
    // The compiler rounds SVG path coordinates to two decimal places.
    assert.ok(
      Math.abs(y - dy * extension - (cy + dy * (h / 2 + border - inset))) < (isStore ? .0051 : 1e-6),
      message + ' misses the horizontal side'
    );
    assert.ok(Math.abs(x - cx) <= w / 2, message + ' lies outside the width');
  }
}

function checkLink(scene: Scene, path: string, j: number, boxes: Box[], name: string) {
  // The final two operands of each absolute M, L or A are the endpoint.
  const segments = (path.match(/[MLA][^MLA]+/g) ?? []).map((s) => s.slice(1).split(' ').slice(-2).map(Number));
  const [from, to] = scene.edges[j];
  checkPort(scene, from, boxes[from], segments[0], segments[1], 0, name + ', link ' + (j + 1) + ' start');
  checkPort(scene, to, boxes[to], segments[segments.length - 1], segments[segments.length - 2], arrow, name + ', link ' + (j + 1) + ' tip');
}

for (const scene of [orders, comparison]) {
  const { name, run, cut, count, edges } = scene;
  const nodes = Math.max(...edges.flat()) + 1;
  test(name + ' connects every shaft and arrowhead to its own box', () => {
    assert.equal(run.length, count);
    const ranked = [...run].sort((a, b) => b[0] - a[0]);
    ranked.forEach(([cost, , boxes, paths], i) => {
      const name = `Layout ${i + 1}, score ${cost.toFixed(2)}`;
      assert.equal(boxes.length, nodes, name);
      assert.equal(paths.length, edges.length, name);
      paths.forEach((path, j) => checkLink(scene, path, j, boxes, name));
    });
  });

  test(name + ' runs for seven seconds and ends with the compiler pick', () => {
    const duration = cut.reduce((sum, [, ms]) => sum + ms, 0);
    assert.ok(Math.abs(duration - 7000) < 50);
    const film = cut.map(([id]) => run[id - 1]);
    assert.equal(film.at(-1), run.reduce((a, b) => a[0] <= b[0] ? a : b));
    for (let i = 1; i < film.length; i++) assert.ok(film[i][0] < film[i - 1][0]);
  });
}

test('each frame keeps the group members and routing details from the compiler', () => {
  const featured = new Set(orderHighlights.map(([id]) => orderRun[id - 1]));
  for (const frame of orderRun) {
    const [, , boxes, , [x, y, w, h], labels, doors, dashes] = frame;
    assert.equal(labels.length, 7);
    assert.ok(doors.length);
    assert.equal(dashes.length, 3);
    boxes.forEach(([cx, cy, width, height], id) => {
      const inside = cx - width / 2 >= x && cx + width / 2 <= x + w &&
        cy - height / 2 >= y && cy + height / 2 <= y + h;
      if (!orders.frameless.includes(id)) assert.ok(inside);
      // The unfiltered search includes discarded layouts with a foreign
      // node in the group. The public highlights must keep clients outside.
      else if (featured.has(frame)) assert.ok(!inside);
    });
  }
});

test('the comparison keeps links attached between layouts', () => {
  const film = shopHighlights.map(([id]) => shopRun[id - 1]);
  const { transitions } = planFilmMotion(film);
  transitions.forEach(({ from, to, outgoing, incoming }, index) => {
    for (let i = 1; i < 10; i++) {
      const t = i / 10;
      const name = 'Transition ' + (index + 1) + ' at ' + t;
      const before: Box[] = [], after: Box[] = [];
      from.cells.forEach(({ x, y, id }, slot) => {
        const target = to.cells[slot];
        const [, , width, height] = film[index][2][id];
        const box: Box = [x + (target.x - x) * t, y + (target.y - y) * t, width, height];
        before[id] = box;
        after[target.id] = box;
      });
      outgoing.forEach((sample, j) => checkLink(comparison, sample(t), j, before, name));
      incoming.forEach((sample, j) => {
        if (sample) checkLink(comparison, sample(1 - t), j, after, name);
      });
    }
  });
});

test('the winning frame matches the published Order processing SVG', () => {
  const svg = readFileSync(join(import.meta.dirname, '../examples/order-processing.svg'), 'utf8');
  const [, , boxes, paths, area, origins] = orderRun[orderHighlights.at(-1)![0] - 1];
  // SVG coordinates include the page margin and header.
  const [left, top] = [48, 128];
  const [x, y, w, h] = area;
  assert.ok(svg.includes(`<rect x="${left + x}" y="${top + y}" width="${w}" height="${h}"`));
  for (const [cx, cy] of boxes) {
    assert.ok(svg.includes(`<text x="${left + cx}" y="${top + cy + 16}"`) ||
      svg.includes(`<text x="${left + cx}" y="${top + cy + 13}"`));
  }
  for (const [x, y] of origins) {
    assert.ok(svg.includes(`<text x="${+(left + x).toFixed(2)}" y="${+(top + y).toFixed(2)}"`));
  }
  for (const path of paths) {
    const absolute = path.replace(/[MLA][^MLA]+/g, (segment) => {
      const args = segment.slice(1).split(' ').map(Number);
      args[args.length - 2] += left;
      args[args.length - 1] += top;
      return segment[0] + args.join(' ');
    });
    assert.ok(svg.includes(`<path d="${absolute}"`));
  }
});

test('The particle film slows down and reserves the final interval for the winning diagram', () => {
  const { times, settle, duration, positionAt } = particleTimeline(orderRun.length);
  assert.equal(times.length, orderRun.length);
  assert.equal(times[0], 0);
  assert.equal(times.at(-2), settle);
  assert.equal(times.at(-1), duration);
  assert.ok(duration - settle > 1000);
  assert.equal(positionAt(-1), 0);
  assert.equal(positionAt(duration + 1), 1000);
  let previous = 0;
  for (let i = 1; i < times.length; i++) {
    const interval = times[i] - times[i - 1];
    assert.ok(interval > previous);
    previous = interval;
  }
});

test('Seeking and resuming preserve the particle phase, including during the morph', () => {
  const { timeAt, positionAt, duration } = particleTimeline(orderRun.length);
  for (let i = 0; i < orderRun.length; i++) {
    const cursor = 1000 * i / (orderRun.length - 1);
    assert.ok(Math.abs(positionAt(timeAt(cursor)) - cursor) < 1e-8);
  }
  for (let t = 0; t < duration; t += 1000 / 60) {
    assert.ok(Math.abs(timeAt(positionAt(t)) - t) < 1e-8);
  }
});

test('Only one in ten distinct points already on the block survives the search', () => {
  const block = Array.from({ length: 60 }, (_, i) => i + ' 20');
  const shifted = block.map((_, i) => i + ' 21');
  const candidates = [shifted, block.slice(0, 40), block.slice(20), block];
  const retained = retainedDots(block, candidates);
  assert.equal(retained.size, 6);
  for (const [point, visit] of retained) {
    assert.ok(block.includes(point));
    assert.ok(candidates[visit].includes(point));
  }
  assert.deepEqual(retainedDots(block, candidates), retained);
  assert.equal(retainedDots(shifted, [block]).size, 0);
});

test('Repeated visits and partial overlaps never inflate the number of fixed dots', () => {
  const outline = Array.from({ length: 60 }, (_, i) => '20 ' + i);
  const partial = outline.slice(15, 44);
  const retained = retainedDots(outline, Array(100).fill(partial));
  assert.equal(retained.size, 2);
  assert.ok([...retained.keys()].every(key => partial.includes(key)));
  assert.equal(retainedDots(outline, [partial.slice(0, 9)]).size, 0);
});

const best = orderRun.reduce((a, b) => a[0] <= b[0] ? a : b);
const alignment = layoutTimeline(orderRun, best);

test('Alignment stops on recorded layouts in descending score order and finishes on the exact winner', () => {
  const { frames, stops, step, positionAt, timeAt, duration, frameAt } = alignment;
  assert.equal(stops.length, frames.length);
  assert.equal(frameAt(duration), best);
  for (const [i, frame] of frames.entries()) {
    assert.ok(orderRun.includes(frame));
    assert.equal(step(stops[i]), i);
    assert.equal(frameAt(stops[i]), frame);
    if (i) assert.ok(frame[0] < frames[i - 1][0]);
  }
  assert.deepEqual(frames.map(f => f[3].join('').split('A').length - 1), [2, 2, 1, 0]);
  assert.equal(positionAt(-1), 0);
  assert.equal(positionAt(duration + 1), 1000);
  for (let ms = 0; ms <= duration; ms += 16) {
    assert.ok(Math.abs(timeAt(positionAt(ms)) - ms) < 1e-8);
  }
});

test('Alignment keeps both external ports attached as each elbow straightens', () => {
  // At Stripe the shaft ends one arrow length away from the icon.
  // Web shop is the origin of its link, so its port has no arrow offset.
  function port([x, y, w, h]: Box, [px, py]: number[], notch: number) {
    const radius = Math.hypot((px - x) / (w / 2 + notch), (py - y) / (h / 2 + notch));
    assert.ok(Math.abs(radius - 1) < 1e-6);
  }
  let previous: number[] = [];
  for (let ms = 0; ms <= alignment.duration; ms += 10) {
    const [, , boxes, paths] = alignment.frameAt(ms);
    assert.deepEqual(boxes.slice(1, 7), best[2].slice(1, 7));
    const shop = paths[0].slice(1).split('L')[0].split('A')[0].split(' ').map(Number);
    const stripe = paths[6].split(/[LA]/).at(-1)!.split(' ').slice(-2).map(Number);
    port(boxes[0], shop, 0);
    port(boxes[7], stripe, arrow);
    assert.ok(paths[0].endsWith('L228 136'));
    assert.ok(paths[6].startsWith('M849 136L'));
    checkLink(orders, paths[7], 7, boxes, 'Carrier API');
    const points = [...shop, ...stripe];
    if (previous.length) assert.ok(points.every((v, j) => Math.abs(v - previous[j]) < 10));
    previous = points;
  }
});

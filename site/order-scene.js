import { setBox } from './film';

// The compiler places the group, its openings, and the link labels separately.
// Keep those coordinates with each drawing, including in the full replay.
export function createOrderScene(drawing, highlights) {
  const platform = drawing.querySelector('.boundary');
  const openings = drawing.querySelector('.openings');
  const title = drawing.querySelector('.group-title');
  const actors = [...drawing.querySelector('.actors').children];
  const links = [...drawing.querySelector('.links').children];
  const labels = [...drawing.querySelector('.edge-labels').children];
  const queue = drawing.querySelector('.queue');
  const labelEdges = [0, 1, 2, 3, 6, 7];
  const mix = (a, b, t) => a + (b - a) * t;
  const smooth = (t) => t * t * (3 - 2 * t);
  const clamp = (v) => Math.min(1, Math.max(0, v));
  const same = (a, b) => a.every((value, i) => value === b[i]);

  function position(element, [x, y]) {
    element.setAttribute('x', x);
    element.setAttribute('y', y);
  }

  function place(actor, [x, y, width, height]) {
    actor.setAttribute('transform', 'translate(' + x + ' ' + y + ')');
    const outline = actor.firstElementChild;
    if (outline.tagName !== 'rect') return;
    setBox(outline, 0, 0, width, height);
    if (actor === queue) {
      const offset = width / 2 - 112;
      queue.children[1].setAttribute('transform', 'translate(' + -offset + ' 0)');
      queue.children[2].setAttribute('transform', 'translate(' + offset + ' 0)');
    }
  }

  function group([x, y, w, h]) {
    position(platform, [x, y]);
    platform.setAttribute('width', w);
    platform.setAttribute('height', h);
  }

  function route(i, frame) {
    links[i].setAttribute('d', frame[3][i]);
    if (i >= 3 && i <= 5) links[i].setAttribute('stroke-dasharray', frame[7][i - 3]);
  }

  function render(frame, index, short, width, height) {
    const [, bounds, boxes, , area, origins, doors] = frame;
    // Keep the title and key fixed and center the diagram below them.
    const left = (1200 - width) / 2;
    drawing.setAttribute('viewBox', [left, -90, width, height + 90].join(' '));
    const dx = (1200 - bounds[2]) / 2;
    const dy = (height - bounds[3]) / 2;
    composition.setAttribute('transform', 'translate(' + dx + ' ' + dy + ')');
    group(area);
    openings.setAttribute('d', doors);
    position(title, origins[0]);
    actors.forEach((element, i) => place(element, boxes[i]));
    links.forEach((_, i) => route(i, frame));
    labels.forEach((label, i) => position(label, origins[i + 1]));
  }

  // Hold unchanged services still. Slide into empty slots and dissolve swaps
  // in place, so text never travels across another service. Retire changed
  // connectors first, and reveal their replacements once the nodes settle.
  const composition = drawing.querySelector('.composition');
  const transitions = highlights.slice(1).map((to, i) => {
    const from = highlights[i];
    const moves = from[2].map((box, j) => {
      const target = to[2][j];
      if (same(box, target)) return 'hold';
      const occupied = from[2].some(([x, y]) => x === target[0] && y === target[1]);
      if (occupied && to[2].some((other) => same(other, box))) return 'swap';
      if (!occupied && box[2] === target[2] && (box[0] === target[0] || box[1] === target[1])) return 'slide';
      return 'fade';
    });
    const changed = from[3].map((path, j) => path !== to[3][j]);
    return { from, to, moves, changed };
  });
  let active = false;
  function interpolate(index, progress, width, height) {
    active = true;
    const { from, to, moves, changed } = transitions[index];
    const frame = progress < .5 ? from : to;
    const t = smooth(clamp((progress - .18) / .64));
    const between = (a, b) => a.map((v, j) => mix(v, b[j], t));
    const [, , w, h] = between(from[1], to[1]);
    composition.setAttribute('transform', 'translate(' + (1200 - w) / 2 + ' ' + (height - h) / 2 + ')');
    group(between(from[4], to[4]));
    position(title, between(from[5][0], to[5][0]));
    // Fade only the changing geometry. Identical links remain continuous.
    const distance = Math.abs(progress - .5);
    const opacity = smooth(clamp((distance - .32) / .18));
    if (from[6] !== to[6]) {
      openings.style.opacity = opacity;
      openings.setAttribute('d', frame[6]);
    }
    actors.forEach((element, j) => {
      if (moves[j] === 'slide') place(element, between(from[2][j], to[2][j]));
      if (moves[j] === 'swap' || moves[j] === 'fade') {
        // When two actors trade cells, keep their outlines in place and
        // change the contents halfway through, while the labels are hidden.
        const alpha = smooth(clamp(distance / .29));
        if (moves[j] === 'swap') {
          element.style.opacity = .62 + .38 * alpha;
          for (const part of element.querySelectorAll('text, .glyph')) part.style.opacity = alpha;
        } else {
          element.style.opacity = alpha;
        }
        place(element, frame[2][j]);
      }
    });
    links.forEach((path, j) => {
      if (!changed[j]) return;
      path.style.opacity = opacity;
      route(j, frame);
    });
    labels.forEach((label, j) => {
      if (!changed[labelEdges[j]] && same(from[5][j + 1], to[5][j + 1])) return;
      label.style.opacity = opacity;
      position(label, frame[5][j + 1]);
    });
  }

  function reset() {
    if (!active) return;
    active = false;
    for (const part of composition.querySelectorAll('[style]')) part.style.removeProperty('opacity');
  }
  return { render, interpolate, reset, primary: 2, radius: (i) => i === 3 ? 54 : 20, padding: 28 };
}

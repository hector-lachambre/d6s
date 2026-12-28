import type { Box, Frame, Point } from './order-run';
import { interpolate as mix, required, setBox } from './drawing';

// The compiler places the group, its openings, and the link labels separately.
// Keep those coordinates with each drawing, including in the full replay.
export function createOrderScene(drawing: SVGSVGElement, highlights: Frame[]) {
  const platform = required<SVGElement>(drawing, '.boundary');
  const openings = required<SVGElement>(drawing, '.openings');
  const title = required<SVGElement>(drawing, '.group-title');
  const actors = [...drawing.querySelectorAll<SVGElement>('.actors > *')];
  const links = [...drawing.querySelectorAll<SVGElement>('.links > *')];
  const labels = [...drawing.querySelectorAll<SVGElement>('.edge-labels > *')];
  const queue = required<SVGElement>(drawing, '.queue');
  const labelEdges = [0, 1, 2, 3, 6, 7];
  const smooth = (t: number) => t * t * (3 - 2 * t);
  const clamp = (v: number) => Math.min(1, Math.max(0, v));
  const same = (a: number[], b: number[]) => a.every((value, i) => value === b[i]);

  function position(element: Element, [x, y]: Point) {
    element.setAttribute('x', String(x));
    element.setAttribute('y', String(y));
  }

  function place(actor: SVGElement, [x, y, width, height]: Box) {
    actor.setAttribute('transform', 'translate(' + x + ' ' + y + ')');
    const outline = actor.firstElementChild;
    if (outline?.tagName !== 'rect') return;
    setBox(outline, 0, 0, width, height);
    if (actor === queue) {
      const offset = width / 2 - 112;
      queue.children[1].setAttribute('transform', 'translate(' + -offset + ' 0)');
      queue.children[2].setAttribute('transform', 'translate(' + offset + ' 0)');
    }
  }

  function group([x, y, w, h]: Box) {
    position(platform, [x, y]);
    platform.setAttribute('width', String(w));
    platform.setAttribute('height', String(h));
  }

  function route(i: number, frame: Frame) {
    links[i].setAttribute('d', frame[3][i]);
    if (i >= 3 && i <= 5) links[i].setAttribute('stroke-dasharray', frame[7][i - 3]);
  }

  function render(frame: Frame, width: number, height: number) {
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
  const composition = required<SVGElement>(drawing, '.composition');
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
  function interpolate(index: number, progress: number, height: number) {
    active = true;
    const { from, to, moves, changed } = transitions[index];
    const frame = progress < .5 ? from : to;
    const t = smooth(clamp((progress - .18) / .64));
    const [, , w, h] = mix(from[1], to[1], t);
    composition.setAttribute('transform', 'translate(' + (1200 - w) / 2 + ' ' + (height - h) / 2 + ')');
    group(mix(from[4], to[4], t));
    position(title, mix(from[5][0], to[5][0], t));
    // Fade only the changing geometry. Identical links remain continuous.
    const distance = Math.abs(progress - .5);
    const opacity = smooth(clamp((distance - .32) / .18));
    if (from[6] !== to[6]) {
      openings.style.opacity = String(opacity);
      openings.setAttribute('d', frame[6]);
    }
    actors.forEach((element, j) => {
      if (moves[j] === 'slide') place(element, mix(from[2][j], to[2][j], t));
      if (moves[j] === 'swap' || moves[j] === 'fade') {
        // When two actors trade cells, keep their outlines in place and
        // change the contents halfway through, while the labels are hidden.
        const alpha = smooth(clamp(distance / .29));
        if (moves[j] === 'swap') {
          element.style.opacity = String(.62 + .38 * alpha);
          for (const part of element.querySelectorAll<SVGElement>('text, .glyph')) part.style.opacity = String(alpha);
        } else {
          element.style.opacity = String(alpha);
        }
        place(element, frame[2][j]);
      }
    });
    links.forEach((path, j) => {
      if (!changed[j]) return;
      path.style.opacity = String(opacity);
      route(j, frame);
    });
    labels.forEach((label, j) => {
      if (!changed[labelEdges[j]] && same(from[5][j + 1], to[5][j + 1])) return;
      label.style.opacity = String(opacity);
      position(label, frame[5][j + 1]);
    });
  }

  function reset() {
    if (!active) return;
    active = false;
    for (const part of composition.querySelectorAll<SVGElement>('[style]')) part.style.removeProperty('opacity');
  }
  return { render, interpolate, reset, primary: 2, radius: (i: number) => i === 3 ? 54 : 20, padding: 28 };
}

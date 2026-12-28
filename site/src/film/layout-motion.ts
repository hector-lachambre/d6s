import type { Box, Frame, Point } from './order-run';
import { interpolate, required } from './drawing.ts';

const ease = (t: number) => t * t * (3 - 2 * t);

// Four measured layouts of the order processing example. The six services
// keep their positions as the three external endpoints come into alignment.
export function layoutTimeline(run: Frame[], winner: Frame) {
  const frames = [run[264], run[226], run[45], winner];
  const stops = [0, 2240, 3500, 5000];
  const moves = [
    { travel: 780, links: [6, 7], axis: 'M1128 30V253M1128 387V574M1120 30H1136M1120 574H1136' },
    { travel: 840, links: [6], axis: 'M849 136H1192M1192 128V144' },
    { travel: 990, links: [0], axis: 'M8 136H239M8 128V144' }
  ];
  const duration = stops[stops.length - 1];
  const positionAt = (ms: number) => Math.max(0, Math.min(1000, 1000 * ms / duration));
  const timeAt = (cursor: number) => duration * cursor / 1000;

  function step(ms: number) {
    const i = stops.findLastIndex(t => t <= ms);
    if (i < 0) return 0;
    if (i === stops.length - 1) return i;
    return i + (ms - stops[i]) / (stops[i + 1] - stops[i]);
  }

  // The elbow has a straight leg and a quarter circle. Once the leg is
  // gone, unwind the arc along the external icon's elliptical clearance.
  // The shaft stops one marker length before an incoming arrow's tip.
  function elbow([x, y, w, h]: Box, [portX, portY]: Point, incoming: boolean) {
    const r = 32;
    const notch = incoming ? 11 : 0;
    const b = h / 2 + notch;
    const dy = y - portY;
    const vertical = dy >= b + r;
    const angle = vertical ? Math.PI / 2 : Math.atan2(r, b) + Math.asin((dy - r) / Math.hypot(b, r));
    const sin = Math.sin(angle), cos = Math.cos(angle);
    const dir = incoming ? 1 : -1;
    const endX = x - dir * (w / 2 + notch) * cos;
    const endY = y - b * sin;
    const tangentX = endX - dir * r * sin;
    const tangentY = portY + r * (1 - cos);
    const arc = `A${r} ${r} 0 0 1 `;
    if (incoming) {
      return 'M' + portX + ' ' + portY + 'L' + tangentX + ' ' + portY +
        arc + endX + ' ' + tangentY + (vertical ? 'L' + endX + ' ' + endY : '');
    }
    return 'M' + endX + ' ' + endY + (vertical ? 'L' + endX + ' ' + tangentY : '') +
      arc + tangentX + ' ' + portY + 'L' + portX + ' ' + portY;
  }

  function frameAt(ms: number): Frame {
    const i = Math.floor(step(ms));
    const end = stops[i + 1];
    const from = frames[i], to = frames[i + 1];
    if (!to) return from;
    const { travel } = moves[i];
    if (ms <= end - travel) return from;
    const t = ease((ms - end + travel) / travel);
    const boxes = from[2].map((box, j) => interpolate(box, to[2][j], t));
    const group = interpolate(from[4], to[4], t);
    const labels = from[5].map((origin, j) => interpolate(origin, to[5][j], t));
    const links = from[3].slice();
    const [shop, gateway, , , , billing, shipping, stripe, carrier] = boxes;
    if (i === 0) {
      links[7] = 'M' + (shipping[0] + shipping[2] / 2 + 1) + ' ' + shipping[1] +
        'L' + (carrier[0] - carrier[2] / 2 - 11) + ' ' + carrier[1];
    }
    if (i <= 1) links[6] = elbow(stripe, [billing[0] + billing[2] / 2 + 1, billing[1]], true);
    if (i === 2) links[0] = elbow(shop, [gateway[0] - gateway[2] / 2 - 12, gateway[1]], false);
    const right = group[0] + group[2];
    const opening = (x: number, y: number) => `M${x} ${y - 12}L${x} ${y + 12}`;
    const doors = opening(group[0], gateway[1]) + opening(right, billing[1]) + opening(right, shipping[1]);
    return [from[0], interpolate(from[1], to[1], t), boxes, links, group, labels, doors, from[7]];
  }

  return { frames, stops, moves, duration, timeAt, positionAt, step, frameAt };
}

export function layoutMotion(run: Frame[], winner: Frame, drawing: SVGSVGElement) {
  const timeline = layoutTimeline(run, winner);
  const { duration, stops, moves, step } = timeline;

  const composition = required<SVGGElement>(drawing, '.composition');
  const platform = required<SVGRectElement>(composition, '.boundary');
  const actors = [...composition.querySelectorAll<SVGElement>('.actors > *')];
  const links = [...composition.querySelectorAll<SVGElement>('.links > *')];
  const labels = [...composition.querySelectorAll<SVGElement>('.edge-labels > *')];
  // Draw each existing outline once, then mark the axis of the next move.
  // The paths, icons and text belong to the same SVG throughout playback.
  const outlines = [platform, ...composition.querySelectorAll('.actors > * > :is(rect, path):first-child')];
  const guide = document.createElementNS('http://www.w3.org/2000/svg', 'path');
  guide.setAttribute('class', 'alignment-guide');
  guide.setAttribute('aria-hidden', 'true');
  const arrivals = [330, 160, -700, 170, 190, 370, 390, 580, 600];
  const connections = [300, 150, 150, 170, 360, 380, 560, 580];
  const labelTimes = [0, 1, 2, 3, 6, 7].map(i => connections[i]);

  function annotate(ms: number, frame: Frame) {
    if (ms >= duration) return clear();
    drawing.classList.add('aligning');
    // Fit only the wider first layout. The heading and key stay stationary.
    const [, , width, height] = frame[1];
    if (width > winner[1][2]) {
      const scale = (winner[1][2] + 40) / (width + 40);
      composition.setAttribute('transform', composition.getAttribute('transform') +
        ` translate(${width / 2} ${height / 2}) scale(${scale}) translate(${-width / 2} ${-height / 2})`);
    }
    const ramp = (start: number, length: number) => ease(Math.max(0, Math.min(1, (ms - start) / length)));
    if (ms < 1280) {
      if (!drawing.classList.contains('drafting')) {
        drawing.classList.add('drafting');
        for (const shape of outlines) shape.setAttribute('pathLength', '1');
      }
      actors.forEach((actor, i) => {
        actor.style.setProperty('--outline-progress', String(ramp(arrivals[i] - 100, 440)));
        actor.style.setProperty('--details', String(ramp(arrivals[i] + 220, 450)));
      });
      links.forEach((link, i) => link.style.opacity = String(.18 + .82 * ramp(connections[i], 340)));
      labels.forEach((label, i) => label.style.opacity = String(ramp(labelTimes[i] + 220, 440)));
      platform.style.setProperty('--outline-progress', String(ramp(-230, 1200)));
    } else finishOutlines();

    const i = Math.floor(step(ms));
    const end = stops[i + 1];
    const start = end - moves[i].travel - 200;
    if (ms <= start) return clearGuide();
    const strength = ramp(start, 230) * (1 - ramp(end - 310, 310));
    const axis = strength * (1 - ramp(end - 450, 260));
    if (guide.getAttribute('d') !== moves[i].axis) {
      clearGuide();
      guide.setAttribute('d', moves[i].axis);
    }
    if (!guide.parentNode) composition.insertBefore(guide, links[0].parentNode);
    guide.style.opacity = String(axis);
    for (const j of moves[i].links) links[j].style.setProperty('--accent', String(strength));
  }

  function clearGuide() {
    if (!guide.parentNode) return;
    guide.remove();
    for (const link of links) link.style.removeProperty('--accent');
  }

  function finishOutlines() {
    if (!drawing.classList.contains('drafting')) return;
    drawing.classList.remove('drafting');
    for (const shape of outlines) shape.removeAttribute('pathLength');
    for (const part of [platform, ...actors]) {
      part.style.removeProperty('--outline-progress');
      part.style.removeProperty('--details');
    }
    for (const part of [...links, ...labels]) part.style.removeProperty('opacity');
  }

  function clear() {
    drawing.classList.remove('aligning');
    finishOutlines();
    clearGuide();
  }
  return { ...timeline, annotate, clear };
}

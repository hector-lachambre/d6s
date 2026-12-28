import type { Box, Point } from './order-run';

// The animation expects a fixed SVG structure rendered by the Film component.
export function required<T extends Element = HTMLElement>(root: ParentNode, selector: string): T {
  const element = root.querySelector<T>(selector);
  if (!element) throw new Error('Missing film element ' + selector);
  return element;
}

export function setBox(rect: Element, x: number, y: number, w: number, h: number) {
  rect.setAttribute('x', String(x - w / 2));
  rect.setAttribute('y', String(y - h / 2));
  rect.setAttribute('width', String(w));
  rect.setAttribute('height', String(h));
}

export function interpolate(a: Box, b: Box, progress: number): Box;
export function interpolate(a: Point, b: Point, progress: number): Point;
export function interpolate(a: number[], b: number[], progress: number) {
  return a.map((value, i) => value + progress * (b[i] - value));
}

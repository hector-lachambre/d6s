// Use the opening section as the vertical unit so a longer page never stretches the film's backdrop.
function elevation(x: number, y: number, install: number, bottom: number, aspect: number) {
  const u = x + .036 * Math.sin(11 * y + 3 * x) + .018 * Math.sin(21 * x + 7 * y);
  const v = y + aspect * (.064 * Math.sin(10 * x + 2 * y) + .019 * aspect * Math.cos(24 * x - 9 * y));
  const peak = (cx: number, cy: number, w: number, h: number) =>
    Math.exp(-(((u - cx) / w) ** 2 + ((v - cy) / (h * aspect)) ** 2));
  return peak(.065, 1.09, .43, .32) + .51 * peak(.34, .94, .22, .21)
    + .87 * peak(1.05, .18, .24, .45) + .36 * peak(.8, 1, .52, .17)
    + .31 * peak(-.04, -.12, .41, .32)
    + .48 * peak(-.08, install - .14, .21, .53)
    + .84 * peak(1.06, install - .13, .33, .39) + .48 * peak(.66, install - .04, .38, .16)
    + .57 * peak(-.12, (install + bottom) / 2, .37, .42)
    + .83 * peak(.97, bottom + .07, .47, .31) + .35 * peak(.57, bottom + .08, .27, .29);
}

// Both renderers read the same grid, including the last sample beyond each edge.
export function sampleTerrain(width: number, height: number, fold: number, install: number) {
  const size = width < 600 ? 3 : 5;
  const columns = Math.ceil(width / size) + 1;
  const rows = Math.ceil(height / size) + 1;
  const levels = Math.min(42, Math.max(17, Math.round(width / 36)));
  // Compress the ridges on narrow screens so they fit between the stacked panels.
  const aspect = Math.min(1, Math.max(.65, width / fold));
  const installY = install / fold;
  const bottom = height / fold;
  const values = new Float32Array(columns * rows);
  for (let row = 0; row < rows; row++) {
    for (let col = 0; col < columns; col++) {
      values[row * columns + col] = elevation(col * size / width, row * size / fold, installY, bottom, aspect);
    }
  }
  return { width, height, size, columns, rows, levels, values };
}

export type Terrain = ReturnType<typeof sampleTerrain>;

export function drawContours(canvas: HTMLCanvasElement, field: Terrain) {
  const { width, height, size, columns, rows, levels, values } = field;
  const scale = Math.min(devicePixelRatio, 2, Math.sqrt(6000000 / (width * height)));
  canvas.width = Math.round(width * scale);
  canvas.height = Math.round(height * scale);
  const ctx = canvas.getContext('2d');
  if (!ctx) return;
  ctx.scale(canvas.width / width, canvas.height / height);

  // Marching squares, with a single stroke per elevation.
  const paths = Array.from({ length: 2 * levels }, () => new Path2D());
  for (let row = 1; row < rows; row++) {
    for (let col = 1; col < columns; col++) {
      const x = col * size, y = row * size;
      const i = row * columns + col;
      const a = values[i - columns - 1] * levels, b = values[i - columns] * levels;
      const c = values[i] * levels, d = values[i - 1] * levels;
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
  }

  ctx.lineCap = 'round';
  paths.forEach((path, i) => {
    ctx.globalAlpha = Math.min(1, i / levels) ** .85;
    ctx.strokeStyle = i % 5 === 0 ? '#3d9bff' : '#1864d1';
    ctx.lineWidth = i % 5 === 0 ? 1.15 : .85;
    ctx.stroke(path);
  });
}

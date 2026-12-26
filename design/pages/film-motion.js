const mixFilmValue = (x, y, t) => x + (y - x) * t;

function planFilmMotion(frames) {
  const mix = mixFilmValue;
  function grid([, , boxes, paths]) {
    const cells = boxes.map(([x, y], id) => ({ x, y, id })).sort((a, b) => a.y - b.y || a.x - b.x);
    // Match cells by position so that swapping services never sends a label
    // across the diagram. A detour outside the grid must not move its center.
    const columns = [...new Set(cells.map((cell) => cell.x))].sort((a, b) => a - b);
    const rows = [...new Set(cells.map((cell) => cell.y))];
    const cx = (columns[0] + columns.at(-1)) / 2;
    const cy = (rows[0] + rows.at(-1)) / 2;
    return { cells, columns, rows, cx, cy, paths };
  }

  const grids = frames.map(grid);

  // Move the ports rigidly with their boxes. Only the space between columns
  // and rows can stretch. Leave room for the SVG marker at the end of a shaft.
  function shift(value, from, to, margin) {
    for (let i = 0; i < from.length - 1; i++) {
      const start = from[i] + margin;
      const end = from[i + 1] - margin;
      if (value <= start) return to[i] - from[i];
      if (value < end) return mix(to[i] - from[i], to[i + 1] - from[i + 1], (value - start) / (end - start));
    }
    return to.at(-1) - from.at(-1);
  }

  // The recorded paths contain absolute M, L and A commands. Interpolate
  // only their endpoints, preserving the radii and sweep of each corner.
  function routeMotion(path, from, to) {
    const commands = path.match(/[MLA][^MLA]+/g).map((segment) => {
      const args = segment.slice(1).split(' ');
      const [x, y] = args.splice(-2).map(Number);
      const prefix = segment[0] + (args.length ? args.join(' ') + ' ' : '');
      const dx = shift(x, from.columns, to.columns, 116);
      const dy = shift(y, from.rows, to.rows, 68);
      return (t) => prefix + (x + dx * t) + ' ' + (y + dy * t);
    });
    return (t) => commands.map((command) => command(t)).join('');
  }

  // If both ends stay on the same cells and the turn directions agree,
  // keep one continuous line, including through changes of corner radius.
  function matchingPath(a, b) {
    const pattern = /-?[0-9.]+/g;
    const structure = (path) => path.replace(pattern, '#');
    if (structure(a) !== structure(b)) return null;
    const x = a.match(pattern).map(Number);
    const y = b.match(pattern).map(Number);
    // A link can reverse within the same gap. In that case the endpoints
    // are close but the arrow must change sides instead of sliding across.
    const facing = (coords) =>
      [
        Math.sign(coords[2] - coords[0]),
        Math.sign(coords[3] - coords[1]),
        Math.sign(coords.at(-2) - coords.at(-4)),
        Math.sign(coords.at(-1) - coords.at(-3))
      ].join(',');
    if (facing(x) !== facing(y)) return null;
    if ([0, 1, x.length - 2, x.length - 1].some((i) => Math.abs(x[i] - y[i]) > 64)) return null;
    const flags = (path) =>
      path
        .match(/A[^A-Z]+/g)
        ?.map((arc) => arc.split(' ').slice(3, 5).join(''))
        .join('');
    if (flags(a) !== flags(b)) return null;
    return (t) => {
      let i = -1;
      return a.replace(pattern, () => {
        i++;
        return mix(x[i], y[i], t);
      });
    };
  }

  const transitions = grids.slice(1).map((to, i) => {
    const from = grids[i];
    // Two links can trade places and still draw the same two lines.
    const available = new Set(to.paths);
    const shared = from.paths.map((path) => (available.delete(path) ? () => path : null));
    from.paths.forEach((path, j) => {
      if (shared[j] || !available.has(to.paths[j])) return;
      shared[j] = matchingPath(path, to.paths[j]);
      if (shared[j]) available.delete(to.paths[j]);
    });
    const outgoing = from.paths.map((path, j) => shared[j] || routeMotion(path, from, to));
    const incoming = to.paths.map((path) => (available.has(path) ? routeMotion(path, to, from) : null));
    const destination = from.cells.map((cell) => to.cells.findIndex((target) => target.id === cell.id));
    return { from, to, shared, outgoing, incoming, destination };
  });
  return { grids, transitions };
}

function createFilmMotion(frames, nodes, routes) {
  const drawing = nodes[0].ownerSVGElement;
  const { grids, transitions } = planFilmMotion(frames);
  const mix = mixFilmValue;
  const clamp = (t) => Math.max(0, Math.min(1, t));
  const smooth = (t) => t * t * (3 - 2 * t);

  function overlay(original) {
    const copy = original.cloneNode(true);
    copy.id = 'next-' + original.id;
    copy.setAttribute('aria-hidden', 'true');
    copy.style.pointerEvents = 'none';
    copy.style.display = 'none';
    original.after(copy);
    return copy;
  }
  const nextNodes = overlay(nodes[0].parentNode);
  const nextRoutes = overlay(routes[0].parentNode);
  // The demo may have stopped mid-draw when this overlay was cloned.
  for (const path of nextRoutes.children) path.removeAttribute('style');

  function label(node, opacity, offset) {
    for (const part of node.children) {
      if (part.tagName === 'use') continue;
      part.style.opacity = opacity;
      part.style.translate = offset ? offset + 'px 0' : '';
    }
  }

  let active = false;

  function reset() {
    if (!active) return;
    active = false;
    nextNodes.style.display = nextRoutes.style.display = 'none';
    for (const element of [...nodes, ...routes]) element.style.opacity = '1';
    for (const node of nodes) label(node, '', 0);
  }

  function draw(index, progress, width, height) {
    const { from, to, outgoing, incoming, shared, destination } = transitions[index];
    const t = smooth(progress);
    const cx = mix(from.cx, to.cx, t);
    const cy = mix(from.cy, to.cy, t);
    drawing.setAttribute('viewBox', [cx - width / 2, cy - height / 2, width, height].join(' '));
    if (!active) {
      nextNodes.style.display = nextRoutes.style.display = '';
      active = true;
    }
    function fade(i) {
      const column = (i % from.columns.length) / (from.columns.length - 1);
      const row = Math.floor(i / from.columns.length) / (from.rows.length - 1);
      const phase = progress + (0.5 - column) * 0.28 + (0.5 - row) * 0.07;
      return smooth(clamp((phase - 0.18) / 0.64));
    }
    from.cells.forEach((cell, i) => {
      const target = to.cells[i];
      const current = nodes[cell.id];
      const next = nextNodes.children[target.id];
      const transform = 'translate(' + mix(cell.x, target.x, t) + ' ' + mix(cell.y, target.y, t) + ')';
      current.setAttribute('transform', transform);
      next.setAttribute('transform', transform);
      // Retire each label before either its cell or its name is reused.
      const moving = cell.id !== target.id;
      const blend = moving ? fade(i) : 0;
      const departure = moving ? Math.max(blend, fade(destination[i])) : 0;
      current.style.opacity = 1 - blend;
      next.style.opacity = blend;
      const exit = clamp((departure - 0.28) / 0.22);
      const enter = clamp((blend - 0.5) / 0.22);
      label(current, 1 - exit, -12 * exit);
      label(next, enter, 12 * (1 - enter));
    });
    routes.forEach((path, i) => {
      const next = nextRoutes.children[i];
      path.setAttribute('d', outgoing[i](t));
      path.style.opacity = shared[i] ? 1 : 1 - t;
      if (!incoming[i]) {
        next.style.opacity = 0;
      } else {
        next.setAttribute('d', incoming[i](1 - t));
        next.style.opacity = t;
      }
    });
  }
  return { draw, reset, grids };
}

if (typeof module !== 'undefined') module.exports = { planFilmMotion };

function createShopScene(drawing, highlights) {
  const nodes = [...drawing.querySelector('#nodes').children];
  const routes = [...drawing.querySelector('#routes').children];
  const transition = createFilmMotion(highlights, nodes, routes);

  // Size the actual outline, leaving the glyph, corner radius and name intact.
  // Other animations use the original service definition.
  const service = document.querySelector('#service');
  const outlines = nodes.map((node, i) => {
    const use = node.querySelector('use');
    if (use.getAttribute('href') === '#store') return { use };
    const rect = service.cloneNode();
    rect.id = 'film-service-' + i;
    service.after(rect);
    return { use, rect };
  });

  function placeNodes(boxes) {
    boxes.forEach(([x, y, w, h], i) => {
      nodes[i].setAttribute('transform', 'translate(' + x + ' ' + y + ')');
      const { use, rect } = outlines[i];
      if (rect) setBox(rect, 0, 0, w, h);
      else use.setAttribute('transform', 'scale(' + w / 208 + ' ' + h / 112 + ')');
    });
  }

  function enter() {
    for (const { use, rect } of outlines) {
      if (rect) use.setAttribute('href', '#' + rect.id);
    }
  }
  function leave() {
    for (const { use, rect } of outlines) {
      if (rect) use.setAttribute('href', '#service');
      else use.removeAttribute('transform');
    }
  }
  function render(frame, index, short, width, height) {
    const [, [x, y, w, h], boxes, links] = frame;
    const cx = short ? transition.grids[index].cx : x + w / 2;
    const cy = short ? transition.grids[index].cy : y + h / 2;
    drawing.setAttribute('viewBox', [cx - width / 2, cy - height / 2, width, height].join(' '));
    placeNodes(boxes);
    routes.forEach((path, i) => path.setAttribute('d', links[i]));
  }

  return {
    render, enter, leave,
    reset: transition.reset,
    interpolate: transition.draw,
    primary: 1,
    radius: (i) => outlines[i].rect ? 20 : 54,
    padding: 80
  };
}

function elevation(x, y) {
  const u = x + .036 * Math.sin(11 * y + 3 * x) + .018 * Math.sin(21 * x + 7 * y);
  const v = y + .064 * Math.sin(10 * x + 2 * y) + .019 * Math.cos(24 * x - 9 * y);
  const peak = (cx, cy, w, h) => Math.exp(-(((u - cx) / w) ** 2 + ((v - cy) / h) ** 2));
  return peak(.065, 1.09, .43, .32) + .51 * peak(.34, .94, .22, .21)
    + .87 * peak(1.05, .18, .24, .45) + .36 * peak(.8, 1, .52, .17)
    + .31 * peak(-.04, -.12, .41, .32);
}

// Sample a height field in page coordinates. Each row of the mesh is used
// twice, so even on a large display only two rows need to stay in memory.
function drawContours(canvas) {
  const { offsetWidth: width, offsetHeight: height } = canvas;
  const scale = Math.min(devicePixelRatio, 2);
  canvas.width = width * scale;
  canvas.height = height * scale;
  const ctx = canvas.getContext('2d');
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
        function crossing(u, v) {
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
function contourLevels(width) {
  return Math.min(42, Math.max(1, Math.round(width / 36)));
}

const terrain = document.querySelector('.contours');
new ResizeObserver(() => drawContours(terrain)).observe(terrain);

// Only load Three.js for a pointer that can use it. Keep the static canvas
// underneath so reduced motion and unavailable WebGL always have a drawing.
function loadContours(event) {
  if (event.pointerType === 'touch' || motion.matches || terrain.getBoundingClientRect().bottom < event.clientY) return;
  window.removeEventListener('pointermove', loadContours);
  const surface = terrain.cloneNode(false);
  surface.classList.add('interactive');
  const context = surface.getContext('webgl2', { alpha: true, premultipliedAlpha: false });
  if (!context) return;
  const script = document.createElement('script');
  script.src = 'site/dist/contours.js';
  let last = event;
  const track = e => { last = e; };
  window.addEventListener('pointermove', track);
  script.onerror = () => window.removeEventListener('pointermove', track);
  script.onload = () => {
    window.removeEventListener('pointermove', track);
    terrain.after(surface);
    const move = D6sContours.attach(surface, context, elevation, contourLevels, motion);
    move(last);
  };
  document.head.append(script);
}
window.addEventListener('pointermove', loadContours, { passive: true });

const scoring = document.querySelector('.method');
document.addEventListener('pointerdown', event => {
  if (!scoring.contains(event.target)) scoring.open = false;
});
scoring.addEventListener('focusout', event => {
  if (event.relatedTarget && !scoring.contains(event.relatedTarget)) scoring.open = false;
});
document.addEventListener('keydown', event => {
  if (event.key === 'Escape' && scoring.open) {
    event.preventDefault();
    scoring.open = false;
    scoring.querySelector('summary').focus();
  }
});

const featured = examples.find((example) => example.file === 'order-processing');
highlight(document.querySelector('#source'), featured.source);
// Local previews have opaque origins. Keep downloads working over file:// too.
if (location.protocol === 'file:') {
  for (const link of document.querySelectorAll('#download-source, #save-source')) {
    link.href = 'data:text/plain;charset=utf-8,' + encodeURIComponent(featured.source);
  }
}

const notice = document.querySelector('#notice');
let messageTimer;
for (const button of document.querySelectorAll('[data-copy]')) {
  button.onclick = async () => {
    const target = document.getElementById(button.dataset.copy);
    (button.closest('dialog') || document.body).append(notice);
    try {
      await navigator.clipboard.writeText(target.textContent);
      button.querySelector('use').setAttribute('href', '#check');
      setTimeout(() => button.querySelector('use').setAttribute('href', '#copy'), 1600);
      notice.textContent = 'Copied';
    } catch {
      const range = document.createRange();
      range.selectNodeContents(target);
      getSelection().removeAllRanges();
      getSelection().addRange(range);
      notice.textContent = 'Text selected. Use the copy shortcut.';
    }
    clearTimeout(messageTimer);
    messageTimer = setTimeout(() => notice.textContent = '', 2000);
  };
}

const kinds = document.querySelector('.kinds');
const kind = document.querySelector('#kind');
const example = document.querySelector('#example');
const code = document.querySelector('#example-code');
const rendered = document.querySelector('#rendered');
const raw = document.querySelector('#raw');
const fullSize = document.querySelector('#full-size');
const download = document.querySelector('#export');

const viewport = document.querySelector('.viewport');
// The single-column preview follows the SVG's aspect ratio. Keep its size
// when zooming so a tap stays centered on the same part of the drawing.
example.onload = () => {
  const ratio = example.naturalHeight / example.naturalWidth;
  example.closest('figure').style.setProperty('--preview-height', (ratio * 90) + 'vw');
};
const zoom = document.querySelector('#zoom');
zoom.onclick = (event) => {
  const enlarge = zoom.getAttribute('aria-pressed') === 'false';
  const bounds = zoom.getBoundingClientRect();
  const scale = Math.min(bounds.width / example.naturalWidth, bounds.height / example.naturalHeight);
  // Center the enlarged diagram on the tapped point, or its center for keyboard activation.
  const x = event.detail ? (event.clientX - bounds.left - bounds.width / 2) / scale : 0;
  const y = event.detail ? (event.clientY - bounds.top - bounds.height / 2) / scale : 0;
  zoom.setAttribute('aria-pressed', enlarge);
  viewport.scrollLeft = x + (viewport.scrollWidth - viewport.clientWidth) / 2;
  viewport.scrollTop = y + (viewport.scrollHeight - viewport.clientHeight) / 2;
};

const view = document.querySelector('#variant');
let currentExample;

function showSource(show) {
  raw.setAttribute('aria-pressed', show);
  rendered.setAttribute('aria-pressed', !show);
  zoom.setAttribute('aria-pressed', false);
  viewport.hidden = fullSize.hidden = show;
  code.parentElement.hidden = document.querySelector('[data-copy="example-code"]').hidden = !show;
  download.href = 'examples/' + currentExample.file + (show ? '.d6s' : '.svg');
  download.title = show ? 'Download source' : 'Download SVG';
  download.setAttribute('aria-label', download.title);
}

function selectExample(index) {
  const item = examples[index];
  kind.selectedIndex = index;
  kindButtons.forEach((button, i) => button.setAttribute('aria-pressed', i === index));
  const options = [item, ...item.views];
  view.replaceChildren(...options.map((entry, i) => new Option(entry.label, i)));
  view.hidden = !item.views.length;
  const query = searchKind.value.trim().toLowerCase();
  const exact = options.findIndex(entry => entry.label.toLowerCase() === query);
  view.selectedIndex = exact >= 0 ? exact : Math.max(0, options.findIndex(entry => matchesExample(entry, query)));
  showExample(options[view.selectedIndex]);
}

function matchesExample(item, query) {
  return [item.group, item.label, item.kind, item.title, item.reference].join(' ').toLowerCase().includes(query);
}

view.onchange = () => {
  const item = examples[kind.selectedIndex];
  showExample([item, ...item.views][view.selectedIndex]);
};

function showExample(item) {
  currentExample = item;
  example.src = fullSize.href = 'examples/' + item.file + '.svg';
  example.alt = item.title + ' (' + item.label + ')';
  document.querySelector('#filename').textContent = item.file + '.d6s';
  document.querySelector('#reference').href = 'docs/' + item.reference + '.html' + (item.anchor ? '#' + item.anchor : '');
  highlight(code, item.source);
  code.parentElement.scrollTo(0, 0);
  showSource(viewport.hidden);
}

// The same node, link and branch shapes as the diagram families.
const kindIcons = {
  architecture: 'M8 3h8v5H8zM2 16h7v5H2zm13 0h7v5h-7zM12 8v4m-6.5 4v-4h13v4',
  flowchart: 'M2 9h6v6H2zM8 12h4m5-5 5 5-5 5-5-5zM17 7V3h-5m5 14v4h-5',
  sequence: 'M2 3h6v4H2zm14 0h6v4h-6zM5 7v14M19 7v14M5 12h11l-2-2m5 7H8l2-2',
  aws: 'M7 18H6a4.5 4.5 0 0 1-1-8.9A7 7 0 0 1 18.5 10 4 4 0 1 1 18 18H7Z',
  entities: 'M2 3h8v8H2zM2 6h8m4 7h8v8h-8zm0 3h8M10 8h7v5',
  classes: 'M8 2h13v13H8zM8 6h13M8 10h13M5 9H3v12h13v-3',
  timeline: 'M2 12h4m4 0h4m4 0h4M8 10a2 2 0 1 0 .01 0M16 10a2 2 0 1 0 .01 0M8 10V4h4m4 10v6h-4',
  gantt: 'M3 3v18h18M6 4h9v3H6zm4 6h11v3H10zm-4 6h7v2H6z',
  'git-graph': 'M6 7v10M6 3a2 2 0 1 0 .01 0M6 17a2 2 0 1 0 .01 0M18 3a2 2 0 1 0 .01 0M18 7c0 8-12 3-12 10',
  states: 'M5 9a3 3 0 1 0 .01 0M19 9a3 3 0 1 0 .01 0M8 12h8m-3-3 3 3-3 3M5 6q7-7 14 0',
  swimlane: 'M2 4h20v16H2zM2 9h20M12 9v11M5 13h4v3H5zm10 1h4v3h-4z',
  layers: 'M12 3 2 8l10 5 10-5zM2 12l10 5 10-5M2 16l10 5 10-5',
  sankey: 'M3 5c12 0 6 8 18 8M3 10c12 0 6 8 18 8M3 16c10 0 7-11 18-11M3 19c11 0 8-11 18-11',
  tree: 'M4 3v15h9M4 6h9M8 12h5m-5-6v6M13 4h7v4h-7zm0 6h7v4h-7zm0 6h7v4h-7z',
  mindmap: 'M9 9h6v6H9zM9 11C5 11 8 5 2 5m7 8c-4 0-1 6-7 6m13-8c4 0 1-6 7-6m-7 8c4 0 1 6 7 6',
  bar: 'M3 3v18M3 4h13v3H3m0 4h18v3H3m0 4h9v3H3',
  donut: 'M12 2a10 10 0 1 1 0 20 10 10 0 1 1 0-20v5a5 5 0 1 0 0 10 5 5 0 1 0 0-10m5 5h5',
  treemap: 'M2 4h20v16H2zM11 4v16m0-7h11m-5 0v7',
  radar: 'M12 2l10 7-4 12H6L2 9zM12 6l6 5-2 7-8-3-3-5zM12 2v4m10 3-4 2M6 21l2-6',
  packet: 'M2 7h20v14H2zM2 14h20M6 7v7m6-7v7m4 0v7M2 3v1m5-1v1m5-1v1m5-1v1m5-1v1',
  'heatmap': 'M2 3h20v18H2zM2 9h20M2 15h20M9 3v18m6-18v18M10 10l4 4m-4 0 4-4',
  'line': 'M3 3v18h18M4 16l5-8 5 4 7-9M4 19l7-5 5 3 5-6',
  'scatter': 'M3 3v18h18M6 17h1m1-5h1m2 3h1m0-7h1m2 3h1m1-6h1m0 4h1',
  'waterfall': 'M3 21V9h3v12zM6 9h3V4h3v5zm6-5h3v8h-3zM18 12h3v9h-3z',
  'pyramid': 'M12 2l10 19H2zM8 10h8M5 16h14',
  'journey': 'M2 5h20M2 19h20M3 11l6 4 5-7 7 3',
  'service-blueprint': 'M2 4h20v16H2zM2 12h20M9 4v16m6-16v16',
  'event-modeling': 'M5 2h14v4H5zm0 8h14v4H5zm0 8h14v4H5zM12 6v4m0 4v4',
  'kanban': 'M2 3h20v18H2zM9 3v18m6-18v18M5 7h1m6 0h0m6 0h1M5 11h1',
  'story-map': 'M2 4h20v5H2zm0 9h20M3 17h4v4H3zm7 0h4v4h-4zm7 0h4v4h-4z',
  'fishbone': 'M2 12h20m-4-4 4 4-4 4M5 4l5 8-5 8m7-16 5 8-5 8',
  'venn': 'M15 12a6 6 0 1 1-12 0 6 6 0 1 1 12 0M21 12a6 6 0 1 1-12 0 6 6 0 1 1 12 0',
  'loop': 'M19 7a9 9 0 1 0 1 9m-1-14v5h-5M9 12h6m-3-3v6',
  'dependency': 'M4 4h6v4H4zM14 4h6v4h-6zM9 16h6v4H9zM7 8v4h10V8m-5 4v4',
  'wardley': 'M3 3v18h18M6 6l6 5 6-4m-6 4v6M4 6a2 2 0 1 0 4 0 2 2 0 1 0-4 0',
  matrix: 'M3 4h18v16H3zM3 9h18M9 4v16m6-11v11M3 15h18',
  traceability: 'M2 5h20v14H2zM7 5v14m5-14v14m5-14v14M2 12h20',
  'deployment': 'M2 4h20v16H2zM5 8h5v8H5zm9 0h5v8h-5z',
  'data-flow': 'M3 5h18M3 12h18M3 19h18M7 3v18m6-18v18',
  'db-schema': 'M3 3h7v10H3zM3 7h7m4 4h7v10h-7zm0 4h7M10 10h2v8h2',
  'schedule-network': 'M2 9h5v6H2zm8-6h5v6h-5zm0 12h5v6h-5zm8-6h4v6h-4zM7 12l3-6m-3 6 3 6m5 0 3-6m-3-6 3 6',
  quadrant: 'M3 3h18v18H3zM12 3v18m-9-9h18M7.5 6v2m9 8v2'
};

function kindIcon(kind) {
  const svg = document.createElementNS('http://www.w3.org/2000/svg', 'svg');
  const path = document.createElementNS(svg.namespaceURI, 'path');
  svg.setAttribute('viewBox', '0 0 24 24');
  svg.setAttribute('aria-hidden', 'true');
  path.setAttribute('d', kindIcons[kind]);
  svg.append(path);
  return svg;
}

const kindGroups = new Map();
const kindButtons = examples.map(({ group, label, kind: type }, index) => {
  if (!kindGroups.has(group)) {
    const options = document.createElement('optgroup');
    options.label = group;
    kind.append(options);
    const list = document.createElement('div');
    const heading = document.createElement('h3');
    heading.textContent = group;
    list.append(heading);
    kinds.append(list);
    kindGroups.set(group, { list, options });
  }
  const { list, options } = kindGroups.get(group);
  options.append(new Option(label, type));
  const button = document.createElement('button');
  button.append(kindIcon(type), label);
  button.onclick = () => selectExample(index);
  list.append(button);
  return button;
});

const searchKind = document.querySelector('#find-kind');
searchKind.oninput = () => {
  const query = searchKind.value.trim().toLowerCase();
  examples.forEach((item, index) => {
    kindButtons[index].hidden = ![item, ...item.views].some(entry => matchesExample(entry, query));
  });
  for (const { list } of kindGroups.values()) list.hidden = !list.querySelector('button:not([hidden])');
  document.querySelector('#no-results').hidden = kindButtons.some(button => !button.hidden);
  kinds.scrollTop = 0;
};
searchKind.onkeydown = event => {
  if (event.key === 'Enter') kindButtons.find(button => !button.hidden)?.click();
};
kind.onchange = () => selectExample(kind.selectedIndex);
rendered.onclick = () => showSource(false);
raw.onclick = () => showSource(true);
selectExample(examples.findIndex(item => item.kind === 'git-graph'));

const platform = document.querySelector('#platform');
const archives = {
  'linux-x64': 'x86_64-unknown-linux-gnu.tar.gz',
  'linux-arm64': 'aarch64-unknown-linux-gnu.tar.gz',
  'darwin-arm64': 'aarch64-apple-darwin.tar.gz',
  'darwin-x64': 'x86_64-apple-darwin.tar.gz',
  'win32-x64': 'x86_64-pc-windows-msvc.zip'
};
const releases = 'https://github.com/hector-lachambre/d6s/releases/latest/download/d6s-';
function updateDownloads() {
  document.querySelector('#compiler').href = releases + archives[platform.value];
  document.querySelector('#extension').href = releases + 'vscode-' + platform.value + '.vsix';
  document.querySelector('#binary').textContent = platform.value === 'win32-x64' ? 'd6s.exe' : 'd6s';
}
platform.onchange = updateDownloads;
if (navigator.platform.startsWith('Win')) platform.value = 'win32-x64';
else if (navigator.platform.startsWith('Mac')) platform.value = 'darwin-arm64';
else if (/aarch64|arm64/i.test(navigator.platform)) platform.value = 'linux-arm64';
updateDownloads();

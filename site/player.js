import { createFilm } from './film';
import { layoutMotion } from './layout-motion';
import { orderHighlights, orderRun } from './order-run';
import { createOrderScene } from './order-scene';
import { createParticles } from './particles';

export function mountPlayer(root) {
  const controller = new AbortController();
  const { signal } = controller;
  const settings = root.querySelector('.playback-settings');
  document.addEventListener('pointerdown', event => {
    if (!settings.contains(event.target)) settings.open = false;
  }, { signal });
  settings.addEventListener('focusout', event => {
    if (event.relatedTarget && !settings.contains(event.relatedTarget)) settings.open = false;
  }, { signal });
  function closeSettings() {
    settings.open = false;
    settings.querySelector('summary').focus({ preventScroll: true });
  }
  settings.addEventListener('change', closeSettings, { signal });
  document.addEventListener('keydown', event => {
    if (event.key === 'Escape' && settings.open) {
      event.preventDefault();
      closeSettings();
    }
  }, { signal });

  const motion = matchMedia('(prefers-reduced-motion: reduce)');
  const toggle = root.querySelector('#toggle');
  const position = root.querySelector('#position');
  const film = createFilm(root, playback, orderRun, orderHighlights, createOrderScene, createParticles, layoutMotion);
  let cursor, playing, start, request;

  function render() {
    film.draw(cursor, playing);
    const action = playing ? 'Pause' : cursor === 1000 ? 'Replay' : 'Play';
    if (toggle.title === action + ' animation') return;
    toggle.title = action + ' animation';
    toggle.setAttribute('aria-label', toggle.title);
    toggle.querySelector('use').setAttribute('href', '#' + action.toLowerCase());
  }

  function tick(now) {
    if (film.timeline) {
      cursor = film.timeline.positionAt(now - start);
      playing = cursor < 1000;
      render();
    } else advanceLayout(now);
    if (playing) request = requestAnimationFrame(tick);
  }

  function advanceLayout(now) {
    const { delay, next } = film.timing(cursor);
    if (now - start < delay) {
      film.interpolate(Math.max(0, now - start), delay);
    } else {
      start = Math.max(start + delay, now - 16);
      cursor = next;
      playing = cursor < 1000;
      render();
    }
  }

  function playback(run, time = cursor) {
    cancelAnimationFrame(request);
    cursor = time;
    playing = run;
    render();
    start = performance.now() - (film.timeline?.timeAt(cursor) ?? 0);
    if (playing) request = requestAnimationFrame(tick);
  }

  toggle.onclick = () => playback(!playing, cursor === 1000 ? 0 : cursor);
  position.oninput = () => playback(false, 1000 * position.valueAsNumber / Number(position.max));
  motion.addEventListener('change', () => {
    if (motion.matches) playback(false, 1000);
  }, { signal });
  document.addEventListener('visibilitychange', () => {
    if (document.hidden) cancelAnimationFrame(request);
    else if (playing) playback(true);
  }, { signal });

  const output = root.querySelector('.output');
  const demo = root.querySelector('#demo');
  const expanded = root.querySelector('#expanded');
  const enlarge = root.querySelector('#enlarge');
  const sourceDialog = root.querySelector('#source-dialog');

  const zoomFilm = root.querySelector('#zoom-film');
  const diagram = root.querySelector('.diagram-viewport');

  function setZoom(active, x = .5, y = .5) {
    zoomFilm.setAttribute('aria-pressed', active);
    diagram.classList.toggle('zoomed', active);
    if (active) {
      diagram.scrollLeft = x * diagram.scrollWidth - diagram.clientWidth / 2;
      diagram.scrollTop = y * diagram.scrollHeight - diagram.clientHeight / 2;
    }
  }
  zoomFilm.onclick = () => setZoom(!diagram.classList.contains('zoomed'));

  function expand(open) {
    demo.style.minHeight = open ? demo.offsetHeight + 'px' : '';
    if (open) {
      expanded.append(output);
      expanded.showModal();
    } else {
      setZoom(false);
      demo.prepend(output);
      enlarge.focus({ preventScroll: true });
    }
    enlarge.title = open ? 'Close expanded diagram' : 'Expand diagram';
    enlarge.setAttribute('aria-label', enlarge.title);
    enlarge.querySelector('use').setAttribute('href', open ? '#close' : '#expand');
  }
  enlarge.onclick = () => expanded.open ? expanded.close() : expand(true);
  expanded.onclose = () => expand(false);

  // A tap on a label opens a readable view centered on that part of the drawing.
  diagram.onclick = (event) => {
    const bounds = root.querySelector('#drawing').getBoundingClientRect();
    const x = (event.clientX - bounds.left) / bounds.width;
    const y = (event.clientY - bounds.top) / bounds.height;
    if (!expanded.open) expand(true);
    setZoom(!diagram.classList.contains('zoomed'), x, y);
  };

  root.querySelector('#show-code').onclick = () => {
    playback(false);
    sourceDialog.showModal();
  };
  sourceDialog.querySelector('.dismiss').onclick = () => sourceDialog.close();
  for (const dialog of [expanded, sourceDialog]) {
    dialog.onclick = (event) => {
      if (event.target === dialog) dialog.close();
    };
  }

  const params = new URLSearchParams(location.search);
  const order = root.querySelector('#film-order');
  const mode = params.get('film');
  if ([...order.options].some(option => option.value === mode)) order.value = mode;
  film.enter();
  const requested = film.openLayout(Number(params.get('layout')));
  playback(requested === undefined && !motion.matches, requested ?? (motion.matches ? 1000 : 0));

  return () => {
    controller.abort();
    cancelAnimationFrame(request);
    film.leave();
    expanded.onclose = null;
    if (expanded.open) {
      expanded.close();
      demo.prepend(output);
      demo.style.minHeight = '';
    }
    sourceDialog.close();
    for (const element of root.querySelectorAll('button, dialog, .diagram-viewport')) element.onclick = null;
    position.oninput = null;
  };
}

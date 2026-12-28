import { required } from './drawing';
import { createFilm } from './film';

export function mountPlayer(root: HTMLElement) {
  const controller = new AbortController();
  const { signal } = controller;
  const settings = required<HTMLDetailsElement>(root, '.playback-settings');
  document.addEventListener('pointerdown', event => {
    if (event.target instanceof Node && !settings.contains(event.target)) settings.open = false;
  }, { signal });
  settings.addEventListener('focusout', event => {
    if (event.relatedTarget instanceof Node && !settings.contains(event.relatedTarget)) settings.open = false;
  }, { signal });
  function closeSettings() {
    settings.open = false;
    required(settings, 'summary').focus({ preventScroll: true });
  }
  settings.addEventListener('change', closeSettings, { signal });
  document.addEventListener('keydown', event => {
    if (event.key === 'Escape' && settings.open) {
      event.preventDefault();
      closeSettings();
    }
  }, { signal });

  const motion = matchMedia('(prefers-reduced-motion: reduce)');
  const toggle = required(root, '#toggle');
  const position = required<HTMLInputElement>(root, '#position');
  const film = createFilm(root, playback);
  let cursor = 0, playing = false, start = 0, request = 0;

  function render() {
    film.draw(cursor, playing);
    const action = playing ? 'Pause' : cursor === 1000 ? 'Replay' : 'Play';
    if (toggle.title === action + ' animation') return;
    toggle.title = action + ' animation';
    toggle.setAttribute('aria-label', toggle.title);
    required<SVGUseElement>(toggle, 'use').setAttribute('href', '#' + action.toLowerCase());
  }

  function tick(now: number) {
    if (film.timeline) {
      cursor = film.timeline.positionAt(now - start);
      playing = cursor < 1000;
      render();
    } else advanceLayout(now);
    if (playing) request = requestAnimationFrame(tick);
  }

  function advanceLayout(now: number) {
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

  function playback(run: boolean, time = cursor) {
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

  const output = required(root, '.output');
  const demo = required(root, '#demo');
  const expanded = required<HTMLDialogElement>(root, '#expanded');
  const enlarge = required(root, '#enlarge');
  const sourceDialog = required<HTMLDialogElement>(root, '#source-dialog');

  const zoomFilm = required(root, '#zoom-film');
  const diagram = required(root, '.diagram-viewport');

  function setZoom(active: boolean, x = .5, y = .5) {
    zoomFilm.setAttribute('aria-pressed', String(active));
    diagram.classList.toggle('zoomed', active);
    if (active) {
      diagram.scrollLeft = x * diagram.scrollWidth - diagram.clientWidth / 2;
      diagram.scrollTop = y * diagram.scrollHeight - diagram.clientHeight / 2;
    }
  }
  zoomFilm.onclick = () => setZoom(!diagram.classList.contains('zoomed'));

  function expand(open: boolean) {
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
    required<SVGUseElement>(enlarge, 'use').setAttribute('href', open ? '#close' : '#expand');
  }
  enlarge.onclick = () => expanded.open ? expanded.close() : expand(true);
  expanded.onclose = () => expand(false);

  // A tap on a label opens a readable view centered on that part of the drawing.
  diagram.onclick = (event) => {
    const bounds = required<SVGSVGElement>(root, '#drawing').getBoundingClientRect();
    const x = (event.clientX - bounds.left) / bounds.width;
    const y = (event.clientY - bounds.top) / bounds.height;
    if (!expanded.open) expand(true);
    setZoom(!diagram.classList.contains('zoomed'), x, y);
  };

  required(root, '#show-code').onclick = () => {
    playback(false);
    sourceDialog.showModal();
  };
  required(sourceDialog, '.dismiss').onclick = () => sourceDialog.close();
  for (const dialog of [expanded, sourceDialog]) {
    dialog.onclick = (event) => {
      if (event.target === dialog) dialog.close();
    };
  }

  const params = new URLSearchParams(location.search);
  const order = required<HTMLSelectElement>(root, '#film-order');
  const mode = params.get('film');
  if (mode && [...order.options].some(option => option.value === mode)) order.value = mode;
  film.enter();
  const requested = film.openLayout(Number(params.get('layout')));
  // An incoming page transition should land on a stable, replayable diagram.
  const autoplay = requested === undefined && !motion.matches && !document.activeViewTransition;
  playback(autoplay, requested ?? (autoplay ? 0 : 1000));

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
    for (const element of root.querySelectorAll<HTMLElement>('button, dialog, .diagram-viewport')) element.onclick = null;
    position.oninput = null;
  };
}

export function setBox(rect, x, y, w, h) {
  rect.setAttribute('x', x - w / 2);
  rect.setAttribute('y', y - h / 2);
  rect.setAttribute('width', w);
  rect.setAttribute('height', h);
}

// One entry per visible layout, even when the display misses a refresh.
export function createFilm(root, playback, run, cut, createScene, createParticles, layoutMotion) {
  const drawing = root.querySelector('#drawing');
  const slider = root.querySelector('#position');
  const stageName = root.querySelector('#stage-name');
  const motion = matchMedia('(prefers-reduced-motion: reduce)');
  const highlights = cut.map(([id]) => run[id - 1]);
  // On equal costs the compiler keeps the first successful candidate.
  const winner = run.reduce((best, frame) => frame[0] < best[0] ? frame : best);
  const ranked = run.filter((frame) => frame !== winner).sort((a, b) => b[0] - a[0]);
  ranked.push(winner);
  const scene = createScene(drawing, highlights);
  const sequences = { particles: ranked, highlights, score: ranked, search: run };
  const timeline = layoutMotion?.(run, winner, drawing);
  if (timeline) sequences.alignment = timeline.frames;
  const order = root.querySelector('#film-order');
  const number = root.querySelector('#layout-number');
  const count = root.querySelector('#layout-count');
  const score = root.querySelector('#film-score');
  const previous = root.querySelector('#previous-layout');
  const next = root.querySelector('#next-layout');
  const strip = root.querySelector('#filmstrip');
  let frames, last, index, width, height, particles, tracing, charted, alignment;

  const at = (time) => Math.round((time * last) / 1000);
  const positionOf = (i) => (i * 1000) / last;

  function timing(time) {
    const i = at(time);
    const p = i / last;
    const delay =
      frames === highlights
        ? cut[i][1]
        : 23 + 16 * p + 50 * p ** 12 + 225 * p ** 55 + 1350 * p ** 210;
    return { delay, next: positionOf(Math.min(last, i + 1)) };
  }

  function seek(i) {
    if (alignment) {
      const t = timeline.stops[Math.max(0, i)] ?? timeline.duration;
      playback(false, timeline.positionAt(t));
    } else playback(false, positionOf(Math.max(0, Math.min(last, i))));
  }
  previous.onclick = () => seek(index - 1);
  next.onclick = () => seek(index + 1);
  order.onchange = () => {
    enter();
    playback(!motion.matches, motion.matches && charted ? 1000 : 0);
  };

  // Recycle a small set of SVGs as the window moves along the full film.
  function thumbnail() {
    const button = document.createElement('button');
    const ns = drawing.namespaceURI;
    const svg = document.createElementNS(ns, 'svg');
    svg.setAttribute('aria-hidden', 'true');
    const paths = document.createElementNS(ns, 'path');
    svg.append(paths);
    const marks = run[0][2].map((_, i) => {
      const shape = document.createElementNS(ns, 'rect');
      shape.setAttribute('rx', scene.radius(i));
      if (i === scene.primary) shape.classList.add('accent');
      svg.append(shape);
      return shape;
    });
    const label = document.createElement('span');
    button.append(svg, label);
    strip.append(button);
    let frame, offset;
    button.onclick = () => seek(offset);
    return (i) => {
      offset = i;
      const selected = index === i;
      button.setAttribute('aria-current', selected);
      button.tabIndex = selected ? 0 : -1;
      if (frame === frames[i]) return;
      frame = frames[i];
      const [cost, bounds, boxes, links] = frame;
      svg.setAttribute('viewBox', bounds.join(' '));
      paths.setAttribute('d', links.join(' '));
      marks.forEach((rect, n) => setBox(rect, ...boxes[n]));
      label.textContent = cost.toFixed(2);
      button.setAttribute('aria-label', 'Layout ' + (i + 1) + ', score ' + label.textContent);
    };
  }
  const thumbnails = Array.from({ length: 9 }, thumbnail);
  let size = 5;
  function paintStrip() {
    const start = Math.max(0, Math.min(frames.length - size, index - Math.floor(size / 2)));
    for (let i = 0; i < size; i++) thumbnails[i](start + i);
  }
  const observer = new ResizeObserver(([entry]) => {
    if (!entry.contentRect.width || !frames || charted) return;
    size = entry.contentRect.width < 490 ? 5 : entry.contentRect.width < 680 ? 7 : 9;
    Array.from(strip.children).forEach((button, i) => {
      button.hidden = i >= size;
    });
    paintStrip();
  });
  observer.observe(strip);
  strip.onkeydown = (event) => {
    if (!['ArrowLeft', 'ArrowRight'].includes(event.key)) return;
    event.preventDefault();
    seek(index + (event.key === 'ArrowLeft' ? -1 : 1));
    strip.querySelector('[aria-current=true]').focus({ preventScroll: true });
  };

  // The short film uses its score curve as a scrubber. Every vertex is a
  // measured score. The horizontal axis advances one step per frame.
  const line = root.querySelector('#score-line');
  const area = root.querySelector('#score-area');
  const point = root.querySelector('#score-point');
  let points;
  function plotScores() {
    points = frames.map(([cost], i) => {
      const rise = (frames[0][0] - cost) / (frames[0][0] - winner[0]);
      const x = alignment ? timeline.stops[i] / timeline.duration : i / last;
      return [460 * x, 6 + 48 * rise];
    });
    root.querySelector('#score-trail').setAttribute('d', 'M' + points.join('L'));
  }

  function paintCurve(progress = 0) {
    let path = 'M' + points.slice(0, index + 1).join('L');
    let [x, y] = points[index];
    if (progress) {
      x += progress * (points[index + 1][0] - x);
      y += progress * (points[index + 1][1] - y);
      path += 'L' + x + ' ' + y;
    }
    line.setAttribute('d', path);
    area.setAttribute('d', path + 'V60H0Z');
    point.style.left = (x / 460) * 100 + '%';
    point.style.top = (y / 60) * 100 + '%';
  }

  function interpolate(elapsed, delay) {
    if (frames !== highlights || motion.matches || index >= last) return;
    // At the end, give each layout a quiet hold before moving to the next.
    const duration = Math.min(delay, 540);
    const progress = Math.max(0, 1 - (delay - elapsed) / duration);
    if (progress > 0) scene.interpolate(index, progress, width, height);
    paintCurve(elapsed / delay);
  }

  function stage(frame) {
    if (frame === winner) return 'Best layout';
    if (tracing) return index === last - 1 ? 'Resolving' : 'Searching';
    const bends = frame[3].join('').split('A').length - 1;
    return bends + (bends === 1 ? ' bend' : ' bends');
  }

  function draw(time, playing) {
    scene.reset();
    const elapsed = alignment && timeline.timeAt(time);
    const step = alignment ? timeline.step(elapsed) : time * last / 1000;
    index = tracing || alignment ? Math.min(last, Math.floor(step + 1e-8)) : at(time);
    const short = frames === highlights;
    const frame = frames[index];
    const [cost] = frame;
    if (alignment) {
      const layout = motion.matches ? frame : timeline.frameAt(elapsed);
      scene.render(layout, index, true, motion.matches ? layout[1][2] + 40 : width, height);
      if (motion.matches) timeline.clear();
      else timeline.annotate(elapsed, layout);
    } else if (tracing) {
      if (index === last) particles.clear();
      else particles.paint(particles.timeline.timeAt(time));
    } else scene.render(frame, index, short, width, height);
    drawing.classList.toggle('fast', playing && index < last - (short ? 3 : 16));
    number.textContent = String(index + 1).padStart(String(frames.length).length, '0');
    score.textContent = cost.toFixed(2);
    const status = stage(frame);
    stageName.textContent = status;
    stageName.classList.toggle('winner', frame === winner);
    slider.value = alignment ? time : index;
    slider.style.setProperty('--progress', (alignment ? time / 10 : index * 100 / last) + '%');
    slider.setAttribute(
      'aria-valuetext',
      'Layout ' + (index + 1) + ' of ' + frames.length + ', score ' + score.textContent + ', ' + status
    );
    previous.disabled = alignment ? time === 0 : !index;
    next.disabled = alignment ? time === 1000 : index === last;
    if (charted) paintCurve((alignment || tracing) && index < last ? Math.max(0, step - index) : 0);
    else paintStrip();
  }

  function enter() {
    if (alignment) timeline.clear();
    particles?.clear();
    alignment = order.value === 'alignment';
    tracing = order.value === 'particles';
    frames = sequences[order.value];
    charted = alignment || tracing || frames === highlights;
    last = frames.length - 1;
    count.textContent = frames.length;
    const visible = charted ? highlights : frames;
    width = Math.max(...visible.map((f) => f[1][2])) + 40;
    height = Math.max(...visible.map((f) => f[1][3])) + (charted ? scene.padding : 40);
    root.toggleAttribute('data-highlights', charted);
    if (tracing) {
      scene.reset();
      scene.render(winner, last, true, width, height);
      particles ??= createParticles(drawing, frames);
    }
    if (charted) plotScores();
    scene.enter?.();
    slider.max = alignment ? 1000 : last;
    slider.setAttribute('aria-label', alignment ? 'Playback position' : 'Layout number');
  }
  function leave() {
    scene.reset();
    observer.disconnect();
    strip.replaceChildren();
    previous.onclick = next.onclick = order.onchange = strip.onkeydown = null;
    particles?.clear();
    drawing.querySelector('.particles')?.remove();
    timeline?.clear();
    scene.leave?.();
    drawing.classList.remove('fast');
  }
  function openLayout(number) {
    if (!Number.isInteger(number) || number < 1 || number > ranked.length) return;
    order.value = 'score';
    enter();
    return positionOf(number - 1);
  }
  return {
    draw, enter, leave, timing, openLayout, interpolate,
    get timeline() { return alignment ? timeline : tracing ? particles.timeline : null; }
  };
}

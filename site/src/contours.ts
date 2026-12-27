import {
  DataTexture, LinearFilter, Mesh, OrthographicCamera, PlaneGeometry, Scene,
  ShaderMaterial, Vector2, WebGLRenderer,
} from 'three';

// The same sampled relief as the static drawing. Packing it into two channels
// allows bilinear filtering without requiring floating-point texture extensions.
function relief(width: number, height: number, elevation: (x: number, y: number) => number) {
  const columns = Math.ceil(width / 5) + 1;
  const rows = Math.ceil(height / 5) + 1;
  const bytes = new Uint8Array(columns * rows * 4);
  const map = new DataTexture(bytes, columns, rows);
  for (let y = 0; y < rows; y++) {
    for (let x = 0; x < columns; x++) {
      const i = (y * columns + x) * 4;
      const value = Math.round(elevation(5 * x / width, 5 * y / height) * 16384);
      bytes[i] = value >> 8;
      bytes[i + 1] = value & 255;
    }
  }
  map.magFilter = map.minFilter = LinearFilter;
  map.needsUpdate = true;
  return map;
}

const fragmentShader = `
  uniform sampler2D terrain;
  uniform vec2 dimensions, cursor, trail;
  uniform float levels, strength, ratio;
  varying vec2 coord;

  void main() {
    vec2 p = vec2(coord.x, 1.0 - coord.y) * dimensions;
    vec2 sampleAt = (p / 5.0 + 0.5) / (ceil(dimensions / 5.0) + 1.0);
    float ground = dot(texture2D(terrain, sampleAt).rg, vec2(256.0, 1.0)) * (255.0 / 16384.0);

    // A broad rise and a shallower wake bend the isolines as the pointer moves.
    vec2 d = (p - cursor) / 115.0;
    vec2 w = (p - trail) / 162.0;
    float rise = exp(-dot(d, d));
    float wake = exp(-dot(w, w));
    float local = strength * (0.65 * rise + 0.35 * wake);
    float z = levels * ground + strength * (4.6 * rise + 1.7 * wake);
    float line = floor(z + 0.5);
    float major = 1.0 - step(0.5, mod(line, 5.0));
    float gradient = max(0.0001, length(vec2(dFdx(z), dFdy(z))));
    float dist = abs(z - line) / gradient;
    float width = (0.44 + major * 0.15 + 0.35 * local) * ratio;
    float stroke = 1.0 - smoothstep(width - 0.58, width + 0.58, dist);
    vec3 blue = mix(vec3(0.094, 0.392, 0.82), vec3(0.239, 0.608, 1.0), major);
    vec3 color = mix(blue, vec3(0.45, 0.89, 1.0), local);
    float opacity = pow(clamp(line / levels, 0.0, 1.0), 0.85);
    float alpha = stroke * min(1.0, opacity + local * 0.94) * step(0.5, line);
    alpha += local * (0.057 + 0.11 * exp(-dist * 0.42 / ratio));
    gl_FragColor = vec4(color, min(1.0, alpha));
  }
`;

export function attach(
  canvas: HTMLCanvasElement,
  context: WebGL2RenderingContext,
  elevation: (x: number, y: number) => number,
  contourLevels: (width: number) => number,
  motion: MediaQueryList,
  initialEvent: PointerEvent,
) {
  const renderer = new WebGLRenderer({ canvas, context, alpha: true, premultipliedAlpha: false });
  const scene = new Scene();
  const camera = new OrthographicCamera(-1, 1, 1, -1, 0, 2);
  const cursor = new Vector2();
  const trail = new Vector2();
  const target = new Vector2();
  const uniforms = {
    dimensions: { value: new Vector2() }, terrain: { value: null as DataTexture | null },
    ratio: { value: 1 }, levels: { value: 1 },
    cursor: { value: cursor }, trail: { value: trail }, strength: { value: 0 },
  };
  const material = new ShaderMaterial({
    uniforms,
    vertexShader: 'varying vec2 coord; void main(){coord = uv; gl_Position = vec4(position.xy, 0., 1.);}',
    fragmentShader,
  });
  const plane = new PlaneGeometry(2, 2);
  scene.add(new Mesh(plane, material));

  let frame = 0;
  let previous = 0;
  let hold = 0;
  function reset() {
    cancelAnimationFrame(frame);
    frame = 0;
    canvas.classList.remove('active');
    uniforms.strength.value = 0;
  }

  function resize() {
    const { offsetWidth: width, offsetHeight: height } = canvas;
    const size = uniforms.dimensions.value;
    if (size.x === width && size.y === height) return;
    reset();
    if (!width || !height) return;
    const ratio = Math.min(devicePixelRatio, 2, Math.sqrt(3200000 / (width * height)));
    renderer.setPixelRatio(ratio);
    renderer.setSize(width, height, false);
    uniforms.ratio.value = ratio;
    uniforms.levels.value = contourLevels(width);
    uniforms.dimensions.value.set(width, height);
    uniforms.terrain.value?.dispose();
    uniforms.terrain.value = relief(width, height, elevation);
  }

  function animate(now: number) {
    const dt = Math.max(1, Math.min(64, now - previous));
    previous = now;
    cursor.lerp(target, 1 - Math.exp(-dt / 58));
    trail.lerp(cursor, 1 - Math.exp(-dt / 155));
    const active = now < hold;
    const power = uniforms.strength;
    power.value += (Number(active) - power.value) * (1 - Math.exp(-dt / (active ? 110 : 290)));
    // Paint the undisturbed map once, then leave it on screen without a render loop.
    const settled = !active && power.value < 0.003;
    if (settled) power.value = 0;
    renderer.render(scene, camera);
    canvas.classList.add('active');
    frame = settled ? 0 : requestAnimationFrame(animate);
  }

  function move(event: PointerEvent) {
    if (event.pointerType === 'touch' || motion.matches || document.hidden || context.isContextLost()) return;
    const bounds = canvas.getBoundingClientRect();
    const y = event.clientY - bounds.top;
    if (y < 0 || y > bounds.height) {
      hold = 0;
      return;
    }
    target.set(event.clientX - bounds.left, y);
    const now = performance.now();
    hold = now + 540;
    if (frame) return;
    cursor.copy(target);
    trail.copy(target);
    previous = now;
    frame = requestAnimationFrame(animate);
  }
  const controller = new AbortController();
  const { signal } = controller;
  const observer = new ResizeObserver(resize);
  resize();
  observer.observe(canvas);
  window.addEventListener('pointermove', move, { signal, passive: true });
  document.addEventListener('pointerleave', () => { hold = 0; }, { signal });
  window.addEventListener('scroll', () => {
    if (frame && canvas.getBoundingClientRect().bottom <= 0) reset();
    else hold = 0;
  }, { signal, passive: true });
  document.addEventListener('visibilitychange', reset, { signal });
  motion.addEventListener('change', reset, { signal });
  canvas.addEventListener('webglcontextlost', reset, { signal });
  move(initialEvent);
  return () => {
    reset();
    controller.abort();
    observer.disconnect();
    uniforms.terrain.value?.dispose();
    plane.dispose();
    material.dispose();
    renderer.dispose();
    // Fast Refresh can reuse a mounted canvas. Only discard a detached context.
    if (!canvas.isConnected) renderer.forceContextLoss();
  };
}

import {
  DataTexture, LinearFilter, Mesh, OrthographicCamera, PlaneGeometry, Scene,
  ShaderMaterial, Vector2, WebGLRenderer,
} from 'three';
import type { Terrain } from './terrain';

// Only shade the area where the pointer can bend the lines.
const diameter = 800;

// Pack the heights into two channels for bilinear filtering on all WebGL2 devices.
function relief({ columns, rows, values }: Terrain) {
  const bytes = new Uint8Array(values.length * 4);
  const map = new DataTexture(bytes, columns, rows);
  for (let i = 0; i < values.length; i++) {
    const value = Math.round(values[i] * 16384);
    bytes[i * 4] = value >> 8;
    bytes[i * 4 + 1] = value & 255;
  }
  map.magFilter = map.minFilter = LinearFilter;
  map.needsUpdate = true;
  return map;
}

const fragmentShader = `
  uniform sampler2D terrain;
  uniform vec2 origin, cursor, trail;
  uniform float spacing, levels, strength, ratio;
  varying vec2 coord;

  void main() {
    vec2 p = vec2(coord.x, 1.0 - coord.y) * ${diameter}.0;
    vec2 sampleAt = ((p + origin) / spacing + 0.5) / vec2(textureSize(terrain, 0));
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
  field: Terrain,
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
    origin: { value: new Vector2() }, terrain: { value: null as DataTexture | null },
    ratio: { value: 0 }, levels: { value: 1 }, spacing: { value: 1 },
    cursor: { value: new Vector2() }, trail: { value: new Vector2() }, strength: { value: 0 },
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

  function resize(terrain: Terrain) {
    const ratio = Math.min(devicePixelRatio, 1.5);
    if (uniforms.ratio.value !== ratio) {
      renderer.setPixelRatio(ratio);
      renderer.setSize(diameter, diameter);
      uniforms.ratio.value = ratio;
    }
    uniforms.levels.value = terrain.levels;
    uniforms.spacing.value = terrain.size;
    uniforms.terrain.value?.dispose();
    uniforms.terrain.value = relief(terrain);
  }

  function animate(now: number) {
    const dt = previous ? Math.max(1, Math.min(64, now - previous)) : 0;
    previous = now;
    cursor.lerp(target, 1 - Math.exp(-dt / 58));
    trail.lerp(cursor, 1 - Math.exp(-dt / 155));
    const active = now < hold;
    const power = uniforms.strength;
    power.value += (Number(active) - power.value) * (1 - Math.exp(-dt / (active ? 110 : 290)));
    if (!active && power.value < 0.003) return reset();

    // Smooth in viewport coordinates, then sample the terrain under the pointer.
    const left = Math.round(cursor.x) - diameter / 2;
    const top = Math.round(cursor.y) - diameter / 2;
    const origin = uniforms.origin.value.set(left + window.scrollX, top + window.scrollY);
    uniforms.cursor.value.set(cursor.x - left, cursor.y - top);
    uniforms.trail.value.set(trail.x - left, trail.y - top);
    canvas.style.transform = `translate(${origin.x}px, ${origin.y}px)`;
    renderer.render(scene, camera);
    canvas.classList.add('active');
    frame = requestAnimationFrame(animate);
  }

  function move(event: PointerEvent) {
    if (event.pointerType === 'touch' || motion.matches || document.hidden || context.isContextLost()) return;
    target.set(event.clientX, event.clientY);
    const now = performance.now();
    hold = now + 540;
    if (frame) return;
    cursor.copy(target);
    trail.copy(target);
    previous = 0;
    frame = requestAnimationFrame(animate);
  }

  const controller = new AbortController();
  const { signal } = controller;
  resize(field);
  window.addEventListener('pointermove', move, { signal, passive: true });
  document.addEventListener('pointerleave', () => { hold = 0; }, { signal });
  document.addEventListener('visibilitychange', reset, { signal });
  motion.addEventListener('change', () => { if (motion.matches) reset(); }, { signal });
  canvas.addEventListener('webglcontextlost', reset, { signal });
  move(initialEvent);

  function dispose() {
    reset();
    controller.abort();
    uniforms.terrain.value?.dispose();
    plane.dispose();
    material.dispose();
    renderer.dispose();
    // Fast Refresh can reuse a mounted canvas. Only discard a detached context.
    if (!canvas.isConnected) renderer.forceContextLoss();
  }
  return { resize, dispose };
}

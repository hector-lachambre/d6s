import { execFileSync } from 'node:child_process';
import { copyFileSync, mkdirSync, writeFileSync } from 'node:fs';
import { build } from 'esbuild';
import { renderDocs } from './src/docs.mjs';

process.chdir(import.meta.dirname);
mkdirSync('dist', { recursive: true });
const { search, sources } = renderDocs();
// Render only the examples referenced by the manual, using this checkout's compiler and locks.
execFileSync('cargo', ['run', '--quiet', '--release', '--locked', '--', 'build',
  '--theme', 'dark', '--out', 'site/dist/dark', ...sources], { cwd: '..', stdio: ['ignore', 'ignore', 'inherit'] });
writeFileSync('dist/search.js', `const entries = ${JSON.stringify(search)};\n`);
copyFileSync('node_modules/three/LICENSE', 'dist/three-LICENSE.txt');
await build({
  entryPoints: ['src/contours.js'],
  outfile: 'dist/contours.js',
  bundle: true,
  minify: true,
  format: 'iife',
  globalName: 'D6sContours',
  banner: { js: '/*! Includes Three.js, MIT license. See three-LICENSE.txt. */' },
});
console.log(`Built ${search.length} documentation pages and the contour animation.`);

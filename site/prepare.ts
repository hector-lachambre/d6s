import { execFileSync } from 'node:child_process';
import { copyFileSync, mkdirSync, readdirSync, rmSync } from 'node:fs';
import { dirname } from 'node:path';
import { examples } from './src/catalog.ts';
import { pages, readPage } from './src/docs.ts';

function copy(file: string, source = '../' + file) {
  mkdirSync(dirname('public/' + file), { recursive: true });
  copyFileSync(source, 'public/' + file);
}

for (const path of ['LICENSE', 'NOTICE', 'assets/aws/LICENSE', 'assets/fonts/OFL.txt',
  'assets/brand/icon.svg', 'assets/brand/logo-dark.svg', 'assets/brand/social-preview.png']) copy(path);
copy('three-LICENSE.txt', 'node_modules/three/LICENSE');
for (const name of ['lucide-react', '@codemirror/autocomplete', '@codemirror/commands', '@codemirror/language',
  '@codemirror/state', '@codemirror/view', '@codemirror/streamparser', '@lezer/common', '@lezer/highlight',
  '@lezer/lr', '@marijn/find-cluster-break', 'crelt', 'style-mod', 'w3c-keyname']) {
  copy('licenses/' + name + '.txt', 'node_modules/' + name + '/LICENSE');
}
// This directory contains only compiler output and copies of the repository examples.
rmSync('public/examples', { recursive: true, force: true });
for (const file of readdirSync('../examples')) {
  if (/\.(svg|d6s)$/.test(file)) copy('examples/' + file);
}

for (const file of ['d6s.js', 'd6s_bg.wasm']) copy('compiler/' + file, '.generated/' + file);

// Use the current compiler and the checked-in layout locks for every dark preview.
const gallery = examples.flatMap(item => [item, ...item.views]);
const sources = new Set(gallery.map(item => 'examples/' + item.file + '.d6s'));
for (const page of pages) {
  const { body = '' } = readPage(page);
  for (const [, file] of body.matchAll(/!\[.*?\]\([./]+examples\/([\w-]+)\.svg\)/g)) {
    sources.add('examples/' + file + '.d6s');
  }
}
execFileSync('cargo', ['run', '--quiet', '--release', '--locked', '--', 'build',
  '--theme', 'dark', '--out', 'site/public/examples/dark', ...sources],
  { cwd: '..', stdio: ['ignore', 'ignore', 'inherit'] });

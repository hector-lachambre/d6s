import { existsSync, readdirSync, readFileSync } from 'node:fs';
import { examples } from '../../src/catalog.mjs';
import Playground from './Playground';
import './playground.css';

export const metadata = {
  title: { absolute: 'Playground | d6s' },
  description: 'Edit d6s diagrams, preview changes and export SVG or PNG in your browser.',
};

// Keep the gallery examples first, followed by the rest of the compiler's reference drawings.
function samples() {
  const featured = examples.flatMap(item => [item, ...item.views]);
  const files = new Set(featured.map(item => item.file));
  for (const name of readdirSync('../examples')) {
    if (name.endsWith('.d6s')) files.add(name.slice(0, -4));
  }
  return Array.from(files, file => {
    const path = '../examples/' + file + '.d6s';
    const source = readFileSync(path, 'utf8').replaceAll('\r\n', '\n');
    const [, kind, title] = source.match(/^([\w-]+) "([^"]+)"/);
    const item = featured.find(example => example.file === file) || examples.find(example => example.kind === kind);
    const lock = existsSync(path + '.lock') ? readFileSync(path + '.lock', 'utf8') : null;
    return { file, source, kind, title, label: item.label, lock };
  });
}

export default function PlaygroundPage() {
  return <Playground samples={samples()} />;
}

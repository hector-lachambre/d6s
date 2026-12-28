import { existsSync, readdirSync, readFileSync } from 'node:fs';
import { examples, readExample } from '../../src/catalog.ts';
import { asset } from '../../src/paths';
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
    const { source, kind, title, reference } = readExample(file);
    const item = featured.find(example => example.file === file) ?? featured.find(example => example.reference === reference);
    if (!item) throw new Error('Unknown diagram type in ' + file);
    const lock = existsSync(path + '.lock') ? readFileSync(path + '.lock', 'utf8') : null;
    const svg = 'examples/dark/' + file + '.svg';
    const preview = existsSync('public/' + svg) ? asset(svg) : undefined;
    return { file, source, kind, title, label: item.label, lock, preview };
  });
}

export default function PlaygroundPage() {
  return <Playground samples={samples()} />;
}

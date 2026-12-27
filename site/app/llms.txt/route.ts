import { readFileSync } from 'node:fs';
import { type Example, exampleGroups } from '../../src/catalog.ts';
import { pages } from '../../src/docs.ts';
import { doc, siteUrl } from '../../src/paths.ts';

export const dynamic = 'force-static';

function exampleLink({ kind, label, file, reference, anchor }: Example) {
  const section = anchor ? '#' + anchor : '';
  const page = siteUrl + doc(reference).slice(1) + section;
  return '- [' + label + '](' + page + ') (' + kind + ') · [' + file + '.d6s](' + siteUrl + 'examples/' + file + '.d6s)';
}

export function GET() {
  const lines = [
    '# d6s',
    '',
    '> d6s compiles a plain-text diagram description into SVG or PNG. It places elements and routes links automatically.',
    '',
    'Start with the type and a quoted title. Use stable identifiers for links, quoted labels for display text and # for comments. Check the example for the selected type before choosing statements or options.',
    '',
    '```d6s',
    readFileSync('../examples/photo-sharing.d6s', 'utf8').trimEnd(),
    '```',
    '',
    'Run `d6s check diagram.d6s` to validate the source. Run `d6s build diagram.d6s` to write the SVG. Keep any generated .d6s.lock with its source.',
    '',
    '## Documentation',
    '',
    '- [Complete reference](' + siteUrl + 'llms-full.txt)',
  ];
  for (const { path, label, section } of pages) {
    if (section === 'Getting started' || section === 'Reference') {
      lines.push('- [' + label + '](' + siteUrl + doc(path).slice(1) + ')');
    }
  }
  for (const [group, items] of Object.entries(exampleGroups)) {
    lines.push('', '## ' + group, '');
    for (const item of items) {
      lines.push(exampleLink(item), ...item.views.map(view => '  ' + exampleLink(view)));
    }
  }
  return new Response(lines.join('\n') + '\n');
}

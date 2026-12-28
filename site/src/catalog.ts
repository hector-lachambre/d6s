import { readdirSync, readFileSync, accessSync } from 'node:fs';
import { join } from 'node:path';

const groups: Record<string, [label: string, file: string][]> = {
  'Software design': [
    ['Architecture', 'order-processing'],
    ['Sequence', 'password-reset'],
    ['Classes', 'geometric-shapes'],
    ['Entities', 'online-store'],
    ['Git graph', 'gitflow'],
    ['States', 'order-lifecycle'],
    ['Dependency graph', 'editor-packages'],
    ['Packet', 'frame-header'],
  ],
  'Systems and data': [
    ['AWS', 'three-tier-web-application'],
    ['Deployment diagram', 'forecast-infrastructure'],
    ['Layers', 'application-platform'],
    ['Data flow', 'sensor-data-flow'],
    ['Database schema', 'bookstore-schema'],
  ],
  'Processes': [
    ['Cycle', 'delivery-cycle'],
    ['Flowchart', 'ticket'],
    ['Swimlane', 'recruitment'],
  ],
  'Planning and teams': [
    ['Timeline', 'checkout-incident'],
    ['Gantt', 'office-move'],
    ['Schedule network', 'exhibition-schedule'],
    ['Kanban board', 'publication-board'],
    ['User story map', 'library-releases'],
  ],
  'Service design': [
    ['User journey', 'rail-journey'],
    ['Service blueprint', 'click-and-collect'],
    ['Event modeling', 'conference-booking'],
    ['Wardley map', 'rail-planning'],
  ],
  'Relationships': [
    ['Matrix', 'release-ownership'],
    ['Traceability', 'data-lineage'],
    ['Tree', 'engineering-organisation'],
    ['Mind map', 'product-launch'],
    ['Fishbone diagram', 'dispatch-delays'],
    ['Venn diagram', 'shared-workshop'],
    ['Quadrant', 'migration-risks'],
  ],
  'Charts': [
    ['Bar chart', 'api-response-times'],
    ['Line chart', 'train-ridership'],
    ['Scatter plot', 'bicycle-range'],
    ['Heatmap', 'museum-attendance'],
    ['Donut chart', 'media-storage'],
    ['Radar', 'camera-profiles'],
    ['Waterfall chart', 'library-collection'],
    ['Sankey', 'cloud-costs'],
    ['Treemap', 'bundle-size'],
    ['Pyramid and funnel', 'test-pyramid'],
  ],
};

const variants: Record<string, [label: string, file: string, anchor?: string][]> = {
  pyramid: [['Funnel', 'registration-funnel', 'funnel']],
  architecture: [['Group lanes', 'collections-inventory'], ['Integration', 'archive-platform']],
  flowchart: [['Numbered steps', 'photo-essay']],
  swimlane: [['Process steps', 'journal-publication']],
  tree: [['Nested scopes', 'project-scopes'], ['Organisation chart', 'festival-teams'], ['File tree', 'project-files']],
  layers: [['Columns', 'station-data-stack']],
  matrix: [['Badges', 'research-access']],
  traceability: [['Table', 'ticket-requirements']],
  loop: [['Shared record', 'field-feedback', 'shared-record']],
};

export function readExample(file: string) {
  const base = join(process.cwd(), '../examples', file);
  const source = readFileSync(base + '.d6s', 'utf8').replaceAll('\r\n', '\n');
  const header = source.match(/^([\w-]+) "([^"]+)"/);
  if (!header) throw new Error('Invalid example header in ' + file);
  const [, kind, title] = header;
  const view = source.split('\n', 1)[0].match(/\bview: ([\w-]+)/)?.[1];
  const reference = view ? 'views/' + view : 'kinds/' + kind;
  return { file, source, kind, title, reference };
}

function example(label: string, file: string, anchor?: string) {
  const { source, kind, title, reference } = readExample(file);
  accessSync(join(process.cwd(), '../examples', file + '.svg'));
  accessSync(join(process.cwd(), '../docs', reference + '.md'));
  return { kind, label, file, title, source, reference, anchor };
}

export const examples = Object.entries(groups).flatMap(([group, entries]) =>
  entries.map(([label, file]) => {
    const item = example(label, file);
    const views = (variants[item.kind] || []).map(args => example(...args));
    if (views.some(view => view.kind !== item.kind)) throw new Error('Wrong view for ' + item.kind);
    return { group, ...item, views };
  })
);
export type Example = ReturnType<typeof example>;
export type DiagramType = (typeof examples)[number];
export const exampleGroups: Record<string, DiagramType[]> = {};
for (const item of examples) (exampleGroups[item.group] ??= []).push(item);

const missing = new Set(readdirSync(join(process.cwd(), '../docs/kinds'))
  .filter(name => name.endsWith('.md') && name !== 'README.md')
  .map(name => name.slice(0, -3)));
for (const { kind } of examples) {
  if (!missing.delete(kind)) throw new Error('Duplicate diagram type in catalogue: ' + kind);
}
if (missing.size) throw new Error('Missing examples for: ' + [...missing].join(', '));

const documentedViews = readdirSync(join(process.cwd(), '../docs/views'))
  .filter(name => name.endsWith('.md') && name !== 'README.md');
const views = new Set(examples.flatMap(item => item.views.map(view => view.reference)));
for (const name of documentedViews) {
  if (!views.has('views/' + name.slice(0, -3))) throw new Error('Missing view: ' + name);
}

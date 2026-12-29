// The title and the description of a page in search results and link previews. A page that is not here uses its heading and
// its introduction: add one only when people look for it with other words than those of the reference.
type Entry = { title: string; description: string };

export const home: Entry = {
  title: 'd6s | Open source diagrams as code',
  description: 'Write diagrams in plain text and compile them to SVG or PNG. Use the open source CLI, the VS Code extension or the browser editor.',
};

export const playground: Entry = {
  title: 'Online diagram editor from text | d6s',
  description: 'Create diagrams from text in your browser. Edit working examples, preview changes and export SVG or PNG without installing software.',
};

export const references: Record<string, Entry> = {
  'composition': {
    title: 'Automatic diagram layout and routing | d6s',
    description: 'Learn how d6s positions the elements, routes the links and keeps the layout of a diagram across builds with a lock file.',
  },
  'versions': {
    title: 'Visual diagram diff with Git | d6s',
    description: 'Compare two versions of a diagram and draw what was added, removed and changed in one SVG, with d6s diff.',
  },
  'kinds/aws': {
    title: 'AWS architecture diagrams as code | d6s',
    description: 'Draw AWS architecture diagrams from text with the official AWS icons, regions, VPCs, subnets and the links between services.',
  },
  'kinds/classes': {
    title: 'UML class diagrams as code | d6s',
    description: 'Define UML classes, interfaces, inheritance and associations in text. Compile the class diagram to SVG or PNG.',
  },
  'kinds/entities': {
    title: 'Entity-relationship diagrams (ERD) as code | d6s',
    description: "Create an ER diagram from text with primary keys, foreign keys, cardinalities and crow's foot notation.",
  },
  'kinds/git-graph': {
    title: 'Git branching diagrams from text | d6s',
    description: 'Draw Git branches, commits, merges and release tags from text, with examples of GitFlow and of a hotfix.',
  },
  'kinds/packet': {
    title: 'Packet header diagrams from text | d6s',
    description: 'Describe the header of a binary protocol by field names and bit widths, and compile a packet diagram to SVG or PNG.',
  },
  'kinds/schedule-network': {
    title: 'Critical path network diagrams | d6s',
    description: 'Define tasks, durations and dependencies in text. d6s computes the critical path, the earliest and latest dates and the total float.',
  },
  'kinds/states': {
    title: 'UML state machine diagrams as code | d6s',
    description: 'Describe states, transitions, guards and actions in text. Compile a state machine diagram with an automatic layout.',
  },
  'views/file-tree': {
    title: 'File tree diagrams from text | d6s',
    description: 'Document a directory structure with file and folder icons, descriptions and nested directories. Export it as SVG or PNG.',
  },
  'views/integration': {
    title: 'System integration diagrams | d6s',
    description: 'Show how external systems connect to the services, queues and stores of a platform, with a label on each link.',
  },
};

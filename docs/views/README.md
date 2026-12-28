# Diagram views

A view changes the layout of a diagram. The kind on the first line defines its language.
For example, the same `tree` of `node` blocks can use the default layout,
`[view: file-tree]`, `[view: nested]` or `[view: org-chart]`. The body stays the same.

Some layouts need a specific structure. A numbered sequence needs a single path.
If a layout cannot show all the data, the compiler explains why. Remove the view to
use the default layout. Fixed layouts do not accept grids or change markers.
Comparing two sources with `d6s diff` keeps `lanes` if both versions use it.
Other comparisons use the default layout.

| Kind | View | Example |
|---|---|---|
| [`architecture`](../kinds/architecture.md) | [`lanes`](lanes.md) | Museum collections |
| [`architecture`](../kinds/architecture.md) | [`integration`](integration.md) | Digital archive |
| [`layers`](../kinds/layers.md) | [`columns`](columns.md) | Station operations |
| [`flowchart`](../kinds/flowchart.md) | [`steps`](steps.md) | Preparing a photo essay |
| [`swimlane`](../kinds/swimlane.md) | [`process`](process.md) | Journal publication |
| [`tree`](../kinds/tree.md) | [`file-tree`](file-tree.md) | Rust project layout |
| [`tree`](../kinds/tree.md) | [`nested`](nested.md) | Publishing permissions |
| [`tree`](../kinds/tree.md) | [`org-chart`](org-chart.md) | Festival production |
| [`matrix`](../kinds/matrix.md) | [`badges`](badges.md) | Research data access |
| [`traceability`](../kinds/traceability.md) | [`table`](table.md) | Ticket reservations |

## Migration

Earlier preview builds used separate statements for the same kind of diagram. When
updating those examples, use the family vocabulary in every view.

| Earlier preview | Current source |
|---|---|
| `it-state` | Use `architecture` with `view: lanes`. Replace zones with groups and systems with services. Put issues in descriptions. |
| `dp-integration` | Use `architecture` with `view: integration`. Connect external endpoints to services, stores or queues. |
| `high-level` | Use `layers` with `view: columns`. Replace stages with layers and place shared components in an `across` block. |
| `medallion` | Use [ordinary layers](../../examples/survey-quality.d6s). |
| `steps`, `process` | Connect steps with arrows. In a swimlane, nest each step inside its lane. |
| `nested`, `org-chart` | Use `node` in a `tree`. Put contact details in descriptions. |
| `dp-security-matrix` | Use `matrix` with `view: badges`. Assign values from row to column. Write denials explicitly. |
| `requirement-traceability` | Use `traceability` with `view: table`. Declare stages and items, then list each trace in stage order. |

The `unit-grid` kind from 0.17 is retired. For a count out of 100, use a
[bar](../kinds/bar.md) labelled with the percentage or a [donut](../kinds/donut.md)
with the count and its complement. The old grid syntax is no longer accepted.

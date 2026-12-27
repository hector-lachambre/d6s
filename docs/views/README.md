# Diagram views

A view selects the vocabulary and layout for one kind of diagram. Choose it on the first
line with `[view: name]`. Without a view the kind keeps its default syntax.
Each link below opens the full source and the finished drawing.

| Kind | View | Example |
|---|---|---|
| [`architecture`](../kinds/architecture.md) | [`it-state`](it-state.md) | Museum collections |
| [`architecture`](../kinds/architecture.md) | [`integration`](integration.md) | Digital archive |
| [`layers`](../kinds/layers.md) | [`high-level`](high-level.md) | Station operations |
| [`layers`](../kinds/layers.md) | [`medallion`](medallion.md) | Station usage surveys |
| [`flowchart`](../kinds/flowchart.md) | [`steps`](steps.md) | Preparing a photo essay |
| [`swimlane`](../kinds/swimlane.md) | [`process`](process.md) | Journal publication |
| [`tree`](../kinds/tree.md) | [`nested`](nested.md) | Publishing permissions |
| [`tree`](../kinds/tree.md) | [`org-chart`](org-chart.md) | Festival production |
| [`matrix`](../kinds/matrix.md) | [`access`](access.md) | Research data access |
| [`traceability`](../kinds/traceability.md) | [`requirements`](requirements.md) | Ticket reservations |

## Migration

To update an earlier preview, keep the body and replace the kind on the first line.
For example, `org-chart "Office"` becomes `tree "Office" [view: org-chart]`.
Use `architecture` with `integration` for `dp-integration`, `matrix` with `access` for
`dp-security-matrix` and `traceability` with `requirements` for `requirement-traceability`.
The other former kind names are the view names.

The `unit-grid` kind from 0.17 is retired. For a count out of 100, use a
[bar](../kinds/bar.md) labelled with the percentage or a [donut](../kinds/donut.md)
with the count and its complement. The old grid syntax is no longer accepted.

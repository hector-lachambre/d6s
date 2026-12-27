# Diagram types

This index maps the 54 type references in [Diagram Design](https://github.com/cathrynlavery/diagram-design/tree/987b52658a9dd4f1677a9fdd44c26c41d259bda4)
to d6s syntax. The reference links describe the visual conventions. The d6s links open the supported syntax and examples.

For the full set of d6s kinds, including AWS diagrams, mind maps and donut charts, see the [gallery](kinds/README.md).

## Supported types

| Diagram Design reference | d6s kind | Notes |
|---|---|---|
| [Architecture delta](https://github.com/cathrynlavery/diagram-design/blob/987b52658a9dd4f1677a9fdd44c26c41d259bda4/skills/diagram-design/references/type-architecture-delta.md) | [`architecture`](kinds/architecture.md) | Use the [`delta` option](versions.md) or `d6s diff`. |
| [Architecture](https://github.com/cathrynlavery/diagram-design/blob/987b52658a9dd4f1677a9fdd44c26c41d259bda4/skills/diagram-design/references/type-architecture.md) | [`architecture`](kinds/architecture.md) |  |
| [Axonometric plan](https://github.com/cathrynlavery/diagram-design/blob/987b52658a9dd4f1677a9fdd44c26c41d259bda4/skills/diagram-design/references/type-axonometric-plan.md) | [`axonometric-plan`](kinds/axonometric-plan.md) | Regular plots with building heights and open squares. |
| [Bar chart](https://github.com/cathrynlavery/diagram-design/blob/987b52658a9dd4f1677a9fdd44c26c41d259bda4/skills/diagram-design/references/type-bar.md) | [`bar`](kinds/bar.md) | Horizontal bars. |
| [Data flow](https://github.com/cathrynlavery/diagram-design/blob/987b52658a9dd4f1677a9fdd44c26c41d259bda4/skills/diagram-design/references/type-data-flow.md) | [`data-flow`](kinds/data-flow.md) | Adjacent data transfers with type checking across a grid of roles and phases. |
| [Dependency graph](https://github.com/cathrynlavery/diagram-design/blob/987b52658a9dd4f1677a9fdd44c26c41d259bda4/skills/diagram-design/references/type-dependency.md) | [`dependency`](kinds/dependency.md) | Dependency ranks, fan-in counts and one optional cycle. |
| [Deployment](https://github.com/cathrynlavery/diagram-design/blob/987b52658a9dd4f1677a9fdd44c26c41d259bda4/skills/diagram-design/references/type-deployment.md) | [`deployment`](kinds/deployment.md) | Network boundaries and instance counts on the graph layout engine. |
| [DP integration](https://github.com/cathrynlavery/diagram-design/blob/987b52658a9dd4f1677a9fdd44c26c41d259bda4/skills/diagram-design/references/type-dp-integration.md) | [`dp-integration`](kinds/dp-integration.md) | Protocol-labelled inputs and outputs grouped by interface. |
| [DP security matrix](https://github.com/cathrynlavery/diagram-design/blob/987b52658a9dd4f1677a9fdd44c26c41d259bda4/skills/diagram-design/references/type-dp-security-matrix.md) | [`dp-security-matrix`](kinds/dp-security-matrix.md) | Four effective permission levels. Missing grants default to no access. |
| [Entity relationship model](https://github.com/cathrynlavery/diagram-design/blob/987b52658a9dd4f1677a9fdd44c26c41d259bda4/skills/diagram-design/references/type-er.md) | [`entities`](kinds/entities.md) |  |
| [Event modeling](https://github.com/cathrynlavery/diagram-design/blob/987b52658a9dd4f1677a9fdd44c26c41d259bda4/skills/diagram-design/references/type-event-modeling.md) | [`event-modeling`](kinds/event-modeling.md) | A command, an event and a read model per stage. |
| [Exploded axonometric](https://github.com/cathrynlavery/diagram-design/blob/987b52658a9dd4f1677a9fdd44c26c41d259bda4/skills/diagram-design/references/type-exploded.md) | [`exploded`](kinds/exploded.md) | Two to five rectangular parts on one vertical axis. |
| [Fishbone](https://github.com/cathrynlavery/diagram-design/blob/987b52658a9dd4f1677a9fdd44c26c41d259bda4/skills/diagram-design/references/type-fishbone.md) | [`fishbone`](kinds/fishbone.md) | Ishikawa diagram with categories and one level of causes. |
| [Flowchart](https://github.com/cathrynlavery/diagram-design/blob/987b52658a9dd4f1677a9fdd44c26c41d259bda4/skills/diagram-design/references/type-flowchart.md) | [`flowchart`](kinds/flowchart.md) |  |
| [Gantt](https://github.com/cathrynlavery/diagram-design/blob/987b52658a9dd4f1677a9fdd44c26c41d259bda4/skills/diagram-design/references/type-gantt.md) | [`gantt`](kinds/gantt.md) |  |
| [Git graph](https://github.com/cathrynlavery/diagram-design/blob/987b52658a9dd4f1677a9fdd44c26c41d259bda4/skills/diagram-design/references/type-git-graph.md) | [`git-graph`](kinds/git-graph.md) |  |
| [Heatmap](https://github.com/cathrynlavery/diagram-design/blob/987b52658a9dd4f1677a9fdd44c26c41d259bda4/skills/diagram-design/references/type-heatmap.md) | [`heatmap`](kinds/heatmap.md) | One scale across all cells. |
| [High level](https://github.com/cathrynlavery/diagram-design/blob/987b52658a9dd4f1677a9fdd44c26c41d259bda4/skills/diagram-design/references/type-high-level.md) | [`high-level`](kinds/high-level.md) | Ordered stages with full-width cross-cutting capabilities. |
| [IT current state](https://github.com/cathrynlavery/diagram-design/blob/987b52658a9dd4f1677a9fdd44c26c41d259bda4/skills/diagram-design/references/type-it-state.md) | [`it-state`](kinds/it-state.md) | Department lanes, external systems and explicit issues. |
| [Kanban](https://github.com/cathrynlavery/diagram-design/blob/987b52658a9dd4f1677a9fdd44c26c41d259bda4/skills/diagram-design/references/type-kanban.md) | [`kanban`](kinds/kanban.md) | Column limits and individual card states. |
| [Layers](https://github.com/cathrynlavery/diagram-design/blob/987b52658a9dd4f1677a9fdd44c26c41d259bda4/skills/diagram-design/references/type-layers.md) | [`layers`](kinds/layers.md) |  |
| [Line chart](https://github.com/cathrynlavery/diagram-design/blob/987b52658a9dd4f1677a9fdd44c26c41d259bda4/skills/diagram-design/references/type-line.md) | [`line`](kinds/line.md) | Equally spaced categories and a shared vertical scale. |
| [Loop](https://github.com/cathrynlavery/diagram-design/blob/987b52658a9dd4f1677a9fdd44c26c41d259bda4/skills/diagram-design/references/type-loop.md) | [`loop`](kinds/loop.md) | Clockwise cycle with write-back arrows to one hub. |
| [Medallion](https://github.com/cathrynlavery/diagram-design/blob/987b52658a9dd4f1677a9fdd44c26c41d259bda4/skills/diagram-design/references/type-medallion.md) | [`medallion`](kinds/medallion.md) | Three to six ordered quality tiers. |
| [Packet structure](https://github.com/cathrynlavery/diagram-design/blob/987b52658a9dd4f1677a9fdd44c26c41d259bda4/skills/diagram-design/references/type-packet-structure.md) | [`packet`](kinds/packet.md) | Rows of 8, 16, 32 or 64 bits. |
| [Polar chart](https://github.com/cathrynlavery/diagram-design/blob/987b52658a9dd4f1677a9fdd44c26c41d259bda4/skills/diagram-design/references/type-polar.md) | [`polar`](kinds/polar.md) | Clockwise radial lollipops. |
| [Procedure chart](https://github.com/cathrynlavery/diagram-design/blob/987b52658a9dd4f1677a9fdd44c26c41d259bda4/skills/diagram-design/references/type-procedure-chart.md) | [`procedure-chart`](kinds/procedure-chart.md) | Single-document procedures with seven activity symbols and explicit transfers. |
| [Process](https://github.com/cathrynlavery/diagram-design/blob/987b52658a9dd4f1677a9fdd44c26c41d259bda4/skills/diagram-design/references/type-process.md) | [`process`](kinds/process.md) | One owner, tool and output per sequential step. |
| [Pyramid and funnel](https://github.com/cathrynlavery/diagram-design/blob/987b52658a9dd4f1677a9fdd44c26c41d259bda4/skills/diagram-design/references/type-pyramid.md) | [`pyramid`](kinds/pyramid.md) | Ranked levels or proportional funnel widths. |
| [Quadrant](https://github.com/cathrynlavery/diagram-design/blob/987b52658a9dd4f1677a9fdd44c26c41d259bda4/skills/diagram-design/references/type-quadrant.md) | [`quadrant`](kinds/quadrant.md) |  |
| [Radar](https://github.com/cathrynlavery/diagram-design/blob/987b52658a9dd4f1677a9fdd44c26c41d259bda4/skills/diagram-design/references/type-radar.md) | [`radar`](kinds/radar.md) | Three to five axes on a 0 to 100 scale. |
| [Requirement traceability](https://github.com/cathrynlavery/diagram-design/blob/987b52658a9dd4f1677a9fdd44c26c41d259bda4/skills/diagram-design/references/type-requirement-traceability.md) | [`requirement-traceability`](kinds/requirement-traceability.md) | One source, optional design and optional test per requirement. |
| [Sankey](https://github.com/cathrynlavery/diagram-design/blob/987b52658a9dd4f1677a9fdd44c26c41d259bda4/skills/diagram-design/references/type-sankey.md) | [`sankey`](kinds/sankey.md) |  |
| [SBGN](https://github.com/cathrynlavery/diagram-design/blob/987b52658a9dd4f1677a9fdd44c26c41d259bda4/skills/diagram-design/references/type-sbgn.md) | [`sbgn`](kinds/sbgn.md) | Single-compartment process description subset with typed arcs. |
| [Scatter plot](https://github.com/cathrynlavery/diagram-design/blob/987b52658a9dd4f1677a9fdd44c26c41d259bda4/skills/diagram-design/references/type-scatter.md) | [`scatter`](kinds/scatter.md) | Two independent linear scales. |
| [Sequence](https://github.com/cathrynlavery/diagram-design/blob/987b52658a9dd4f1677a9fdd44c26c41d259bda4/skills/diagram-design/references/type-sequence.md) | [`sequence`](kinds/sequence.md) |  |
| [Service blueprint](https://github.com/cathrynlavery/diagram-design/blob/987b52658a9dd4f1677a9fdd44c26c41d259bda4/skills/diagram-design/references/type-service-blueprint.md) | [`service-blueprint`](kinds/service-blueprint.md) | Stages, visible and internal actions, optional support. |
| [State machine](https://github.com/cathrynlavery/diagram-design/blob/987b52658a9dd4f1677a9fdd44c26c41d259bda4/skills/diagram-design/references/type-state.md) | [`states`](kinds/states.md) |  |
| [Steps](https://github.com/cathrynlavery/diagram-design/blob/987b52658a9dd4f1677a9fdd44c26c41d259bda4/skills/diagram-design/references/type-steps.md) | [`steps`](kinds/steps.md) | Three to seven numbered steps with icons. |
| [Story map](https://github.com/cathrynlavery/diagram-design/blob/987b52658a9dd4f1677a9fdd44c26c41d259bda4/skills/diagram-design/references/type-story-map.md) | [`story-map`](kinds/story-map.md) | Activity backbone and named release slices. |
| [Swimlane](https://github.com/cathrynlavery/diagram-design/blob/987b52658a9dd4f1677a9fdd44c26c41d259bda4/skills/diagram-design/references/type-swimlane.md) | [`swimlane`](kinds/swimlane.md) |  |
| [Timeline](https://github.com/cathrynlavery/diagram-design/blob/987b52658a9dd4f1677a9fdd44c26c41d259bda4/skills/diagram-design/references/type-timeline.md) | [`timeline`](kinds/timeline.md) |  |
| [Tree](https://github.com/cathrynlavery/diagram-design/blob/987b52658a9dd4f1677a9fdd44c26c41d259bda4/skills/diagram-design/references/type-tree.md) | [`tree`](kinds/tree.md) |  |
| [Treemap](https://github.com/cathrynlavery/diagram-design/blob/987b52658a9dd4f1677a9fdd44c26c41d259bda4/skills/diagram-design/references/type-treemap.md) | [`treemap`](kinds/treemap.md) | One level of positive quantities. |
| [UML class diagram](https://github.com/cathrynlavery/diagram-design/blob/987b52658a9dd4f1677a9fdd44c26c41d259bda4/skills/diagram-design/references/type-uml-class.md) | [`classes`](kinds/classes.md) |  |
| [Unit grid](https://github.com/cathrynlavery/diagram-design/blob/987b52658a9dd4f1677a9fdd44c26c41d259bda4/skills/diagram-design/references/type-unit-grid.md) | [`unit-grid`](kinds/unit-grid.md) | One hundred equal cells. |
| [User journey map](https://github.com/cathrynlavery/diagram-design/blob/987b52658a9dd4f1677a9fdd44c26c41d259bda4/skills/diagram-design/references/type-journey.md) | [`journey`](kinds/journey.md) | One journey with a five-point sentiment scale. |
| [Venn diagram](https://github.com/cathrynlavery/diagram-design/blob/987b52658a9dd4f1677a9fdd44c26c41d259bda4/skills/diagram-design/references/type-venn.md) | [`venn`](kinds/venn.md) | Two or three qualitative sets with named intersections. |
| [Wardley map](https://github.com/cathrynlavery/diagram-design/blob/987b52658a9dd4f1677a9fdd44c26c41d259bda4/skills/diagram-design/references/type-wardley.md) | [`wardley`](kinds/wardley.md) | Four evolution bands with visibility inferred from dependency depth. |
| [Waterfall](https://github.com/cathrynlavery/diagram-design/blob/987b52658a9dd4f1677a9fdd44c26c41d259bda4/skills/diagram-design/references/type-waterfall.md) | [`waterfall`](kinds/waterfall.md) | Exact gains, losses and non-negative running balances. |

## Related layouts

These kinds cover part of the subject. They do not implement the full notation.

| Diagram Design reference | d6s kind | Notes |
|---|---|---|
| [Database schema](https://github.com/cathrynlavery/diagram-design/blob/987b52658a9dd4f1677a9fdd44c26c41d259bda4/skills/diagram-design/references/type-db-schema.md) | [`entities`](kinds/entities.md) | Fields and foreign keys, with relations between tables. |
| [Nested](https://github.com/cathrynlavery/diagram-design/blob/987b52658a9dd4f1677a9fdd44c26c41d259bda4/skills/diagram-design/references/type-nested.md) | [`architecture`](kinds/architecture.md) | Use nested groups to express containment. |
| [Organisation chart](https://github.com/cathrynlavery/diagram-design/blob/987b52658a9dd4f1677a9fdd44c26c41d259bda4/skills/diagram-design/references/type-org-chart.md) | [`tree`](kinds/tree.md) | Reporting lines and responsibilities in node descriptions. |
| [Schedule network](https://github.com/cathrynlavery/diagram-design/blob/987b52658a9dd4f1677a9fdd44c26c41d259bda4/skills/diagram-design/references/type-schedule-network.md) | [`gantt`](kinds/gantt.md) | Task dates and dependencies on a calendar. |

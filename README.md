<h1>
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/brand/logo-dark.svg">
    <img src="assets/brand/logo-light.svg" alt="d6s" height="88">
  </picture>
</h1>

A deterministic compiler that turns a text file into a finished diagram, in SVG and PNG.
The name is short for *diagrams*: d, six letters, s.

[Open the playground](https://hector-lachambre.github.io/d6s/playground/) · [Read the documentation](https://hector-lachambre.github.io/d6s/docs/)

[![CI](https://github.com/hector-lachambre/d6s/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/hector-lachambre/d6s/actions/workflows/ci.yml)
[![Release](https://img.shields.io/github/v/release/hector-lachambre/d6s?color=244EDD)](https://github.com/hector-lachambre/d6s/releases/latest)

<p>
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="docs/images/dark/order-processing.svg">
    <img src="examples/order-processing.svg" alt="Order processing: the services of a commerce platform and the messages between them">
  </picture>
</p>

Mermaid and D2 place elements with a single layout algorithm, and the result usually needs a second pass by hand. `d6s`
draws many compositions, scores the real drawings and keeps the best one. A lock file keeps that composition, on every
machine and after an update.

<details>
<summary>Source of this diagram</summary>

```
architecture "Order processing" [legend-dashed: "Asynchronous"]

person web "Web shop" [description: "Next.js"]

# The group encloses the platform's own services and data stores.
group platform "Commerce platform" {
  service gateway "API gateway" [description: "TLS, rate limits", icon: gateway]
  service order "Order service" [highlight, description: "validates and prices"]
  store orders [description: "PostgreSQL"]
  queue events "Order events" [description: "Kafka topic"]
  service billing [description: "invoices and refunds"]
  service shipping [description: "labels and tracking"]
}

# Payment and shipping providers sit outside that boundary.
external stripe [description: "card payments"]
external carrier "Carrier API"

# Solid arrows trace the request through to the database write.
web      ->  gateway           "HTTPS"
gateway  ->  order             "POST /orders"
order    ->  orders            "writes"

# Dashed arrows deliver the order event to both consumers.
order    ..> events            "order.created"
events   ..> billing, shipping
billing  ->  stripe            "charge"
shipping ->  carrier           "book pickup"
```

</details>

## Installation

Each [release](https://github.com/hector-lachambre/d6s/releases/latest) has a binary for Linux, macOS and Windows, with nothing
else to install. On Linux:

```sh
releases=https://github.com/hector-lachambre/d6s/releases/latest/download
curl -L $releases/d6s-x86_64-unknown-linux-gnu.tar.gz | tar xz
sudo install d6s-x86_64-unknown-linux-gnu/d6s /usr/local/bin/
```

The other archives are `aarch64-unknown-linux-gnu`, `aarch64-apple-darwin` (Apple Silicon), `x86_64-apple-darwin` and
`x86_64-pc-windows-msvc`. With a Rust toolchain, the latest sources compile with:

```sh
cargo install --locked --git https://github.com/hector-lachambre/d6s
```

## First diagram

Write this in `photo-sharing.d6s`:

```
architecture "Photo sharing"

# Declare the visitor, the application and its two data stores.
person visitor
service app "Web application"
store accounts [description: "PostgreSQL"]
store photos [description: "object storage"]

# Links use identifiers, so you can change labels without rewriting links.
visitor -> app "HTTPS"
app -> accounts "signs in"
app -> photos "uploads"
```

Then compile it:

```sh
d6s build photo-sharing.d6s --png
```

The compiler writes `photo-sharing.svg` and `photo-sharing.png` next to the source:

<p>
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="docs/images/dark/photo-sharing.svg">
    <img src="examples/photo-sharing.svg" alt="Photo sharing: a visitor, a web application and its two stores" width="560">
  </picture>
</p>

It also writes `photo-sharing.d6s.lock`, which holds the composition. Commit it with the source.

## Kinds of diagrams

The first word of a source is the kind of its diagram. Each page has a drawing and a source to copy, and
[one page](docs/kinds/README.md) shows a drawing of every kind. `d6s new gantt plan.d6s` writes the
source of a page in a file of your own, ready to change.

A [view](docs/views/README.md) changes the layout while keeping the same syntax and data.
For example, add `[view: org-chart]` to the first line of a tree to draw reporting lines.
Run `d6s new tree team.d6s --view org-chart` for a complete example.
For a directory listing, use [`view: file-tree`](docs/views/file-tree.md).

| Kind | Shows |
|---|---|
| [`architecture`](docs/kinds/architecture.md) | Services, stores and queues, what they send to each other, the groups they belong to |
| [`flowchart`](docs/kinds/flowchart.md) | Steps and decisions, from one event to another |
| [`aws`](docs/kinds/aws.md) | An AWS architecture, with the official icons and frames |
| [`sequence`](docs/kinds/sequence.md) | Messages between participants, with the fragments of UML |
| [`entities`](docs/kinds/entities.md) | A data model, its tables and their relations in crow's foot notation |
| [`swimlane`](docs/kinds/swimlane.md) | A process, with one lane for each participant |
| [`states`](docs/kinds/states.md) | The life of an object, from state to state |
| [`timeline`](docs/kinds/timeline.md) | Events and periods, on a scale proportional to time |
| [`gantt`](docs/kinds/gantt.md) | The schedule of a project, with its dates, its critical path and its slack |
| [`git-graph`](docs/kinds/git-graph.md) | Branches, commits and merges |
| [`layers`](docs/kinds/layers.md) | What a system stands on, one layer above the other |
| [`sankey`](docs/kinds/sankey.md) | Where a quantity comes from and where it goes |
| [`tree`](docs/kinds/tree.md) | A hierarchy where each element has one parent |
| [`mindmap`](docs/kinds/mindmap.md) | The ideas around one subject |
| [`quadrant`](docs/kinds/quadrant.md) | Items on two axes, such as effort and value |
| [`bar`](docs/kinds/bar.md) | Quantities compared on a common scale |
| [`donut`](docs/kinds/donut.md) | Each quantity as a share of the total |
| [`treemap`](docs/kinds/treemap.md) | Parts of a total as rectangles with proportional areas |
| [`radar`](docs/kinds/radar.md) | Profiles compared on a common scale across several axes |
| [`packet`](docs/kinds/packet.md) | Fields of a binary header at their bit offsets |
| [`heatmap`](docs/kinds/heatmap.md) | Values at the intersection of rows and columns |
| [`line`](docs/kinds/line.md) | Trends over evenly spaced periods |
| [`scatter`](docs/kinds/scatter.md) | Pairs of measurements on two numeric axes |
| [`waterfall`](docs/kinds/waterfall.md) | Running totals and the changes between them |
| [`pyramid`](docs/kinds/pyramid.md) | Ranked levels or a narrowing sequence of counts |
| [`journey`](docs/kinds/journey.md) | Actions, touchpoints and sentiment over time |
| [`service-blueprint`](docs/kinds/service-blueprint.md) | Customer actions and the work above and below the line of visibility |
| [`event-modeling`](docs/kinds/event-modeling.md) | Commands, domain events and the read models they update |
| [`kanban`](docs/kinds/kanban.md) | Work items by state with optional work in progress limits |
| [`story-map`](docs/kinds/story-map.md) | User activities in order, sliced by release |
| [`fishbone`](docs/kinds/fishbone.md) | Possible causes of an observed effect, grouped by category |
| [`venn`](docs/kinds/venn.md) | Intersections between two or three sets |
| [`matrix`](docs/kinds/matrix.md) | Relationships between rows and columns, including responsibilities and compatibility |
| [`traceability`](docs/kinds/traceability.md) | Linked records across stages, with missing links shown explicitly |
| [`loop`](docs/kinds/loop.md) | A repeating sequence with an optional shared record |
| [`dependency`](docs/kinds/dependency.md) | Dependencies by depth with incoming counts and an optional cycle |
| [`wardley`](docs/kinds/wardley.md) | Visibility and evolution of components in a value chain |
| [`deployment`](docs/kinds/deployment.md) | Runtime instances, network boundaries and replica counts |
| [`data-flow`](docs/kinds/data-flow.md) | Data transformations by owner and stage, with named input and output formats |
| [`db-schema`](docs/kinds/db-schema.md) | SQL tables, column constraints, indexes and column-level foreign keys |
| [`schedule-network`](docs/kinds/schedule-network.md) | Critical paths and total float from task durations and dependencies |
| [`classes`](docs/kinds/classes.md) | The classes of a program, their members, inheritance and relations |

<table>
  <tr>
    <td width="50%">
      <a href="docs/kinds/aws.md">
        <picture>
          <source media="(prefers-color-scheme: dark)" srcset="docs/images/dark/three-tier-web-application.svg">
          <img src="examples/three-tier-web-application.svg" alt="AWS diagram of a three-tier web application">
        </picture>
      </a>
    </td>
    <td width="50%">
      <a href="docs/kinds/entities.md">
        <picture>
          <source media="(prefers-color-scheme: dark)" srcset="docs/images/dark/online-store.svg">
          <img src="examples/online-store.svg" alt="Data model of an online store">
        </picture>
      </a>
    </td>
  </tr>
  <tr>
    <td width="50%">
      <a href="docs/kinds/timeline.md">
        <picture>
          <source media="(prefers-color-scheme: dark)" srcset="docs/images/dark/checkout-incident.svg">
          <img src="examples/checkout-incident.svg" alt="Timeline of an incident">
        </picture>
      </a>
    </td>
    <td width="50%">
      <a href="docs/kinds/git-graph.md">
        <picture>
          <source media="(prefers-color-scheme: dark)" srcset="docs/images/dark/gitflow.svg">
          <img src="examples/gitflow.svg" alt="Git graph of a release cycle">
        </picture>
      </a>
    </td>
  </tr>
</table>

More drawings, with their sources, are in [examples/](examples).

## Commands

```sh
d6s new gantt plan.d6s             # write a first source to change, for this kind of diagram
d6s build diagram.d6s --png        # diagram.svg and diagram.png, next to the source
d6s build diagram.d6s --interactive  # also write diagram.interactive.svg
d6s watch diagram.d6s              # compile again on each save
d6s diff v1.d6s v2.d6s             # draw what changes between two versions, in v2.diff.svg
d6s check docs/*.d6s               # report errors, and write nothing
d6s check --up-to-date docs/*.d6s  # in CI: also report the drawings that have to be built again
d6s grid diagram.d6s               # print the chosen composition as a grid block
d6s icons aws gateway              # search the icons
d6s lsp                            # language server, on the standard input and output
```

`--out` sets the output folder, `--scale` the resolution of the PNG, `--theme` the theme.

The project was called `trame` until version 0.13, and its `.trame` files still compile.

## Interactive SVG

Open the extra SVG in a browser to follow connections. Hover or tab to a node or arrow, click or press Enter
to keep the selection, and click the background to clear it. The file uses CSS and native links and works offline.

The playground opens supported diagrams in interactive mode. Toggle **Interactive preview** to switch to a static
view, or use **Export > Interactive SVG** to save an interactive file. Try the [interactive examples](examples/interactive)
or see [the language guide](docs/language.md#interactive-svg) for supported layouts and link options.

## VS Code

The [extension](editors/vscode/README.md) shows the diagram beside its source while you type, with highlighting, completion,
errors and renaming. It is installed from a file, with the compiler inside:

| System | File |
| --- | --- |
| Linux | [x64](https://github.com/hector-lachambre/d6s/releases/latest/download/d6s-vscode-linux-x64.vsix), [ARM](https://github.com/hector-lachambre/d6s/releases/latest/download/d6s-vscode-linux-arm64.vsix) |
| macOS | [Apple Silicon](https://github.com/hector-lachambre/d6s/releases/latest/download/d6s-vscode-darwin-arm64.vsix), [Intel](https://github.com/hector-lachambre/d6s/releases/latest/download/d6s-vscode-darwin-x64.vsix) |
| Windows | [x64](https://github.com/hector-lachambre/d6s/releases/latest/download/d6s-vscode-win32-x64.vsix) |

In VS Code, run **Extensions: Install from VSIX...** from the command palette and choose the file. On the command line:

```sh
code --install-extension d6s-vscode-linux-x64.vsix
```

An extension installed this way does not update itself: install the file of the new release over it.

## Documentation

- [Using d6s with LLMs](docs/llms.md)
- [Language](docs/language.md): statements, options, icons, grid, numbers, themes and [formal grammar](docs/language.md#formal-grammar)
- [Two versions in one drawing](docs/versions.md): the `delta` option and `d6s diff`
- [Composition](docs/composition.md): lock file, spacing and steps of the compiler

## Limits

- Outside sequences, data models and state machines, an element has no link to itself.
- Up to about 17 elements, the texts stay readable on a page of 1200 pixels. With 28, the page has to be 1600 pixels wide, or
  the diagram split in two.
- The first compilation of a small diagram takes about a second, one of 28 elements about 12 seconds. With its lock
  file, any of them takes less than 50 milliseconds.

## Contributing

The structure of the code, the tests and the release process are in [CONTRIBUTING.md](CONTRIBUTING.md).

## Licence

The code is under the [Apache License 2.0](LICENSE). The AWS Architecture Icons and the Inter fonts are not covered by it:
the icons belong to Amazon Web Services and are published under [CC BY-ND 2.0](assets/aws/LICENSE), the fonts are under the
[SIL Open Font License](assets/fonts/OFL.txt). Details are in [NOTICE](NOTICE).

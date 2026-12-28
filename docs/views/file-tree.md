# File tree

Use [tree syntax](../kinds/tree.md) to show a directory and its contents in source order.
Each level adds one indent. Descriptions share a column to the right of the names.

The root and nodes with children use folder icons. End a name with `/` to show a folder
without listing its contents. Other leaves use file icons. Override any icon with
`icon: repo`, a [custom SVG](../language.md) or `icon: none`.

![Rust project layout](../../examples/project-files.svg)

```
tree "Rust project layout" [view: file-tree, subtitle: "Source files, tests and package metadata"]

# Quote each name to preserve its spelling, case and extension.
node project "trail-map" [icon: repo] {
  node src "src" {
    node routes "routes" {
      node parser "parse.rs" [description: "Read route coordinates"]
      node render "render.rs" [description: "Draw the map", highlight]
    }
    node lib "lib.rs" [description: "Public API"]
    node main "main.rs" [description: "Command-line entry point"]
  }
  node tests "tests" {
    node data "fixtures/" [description: "Sample routes"]
    node export "export.rs" [description: "SVG export tests"]
  }
  node manifest "Cargo.toml" [description: "Package dependencies"]
  node readme "README.md"
}
```

Run `d6s new tree example.d6s --view file-tree` to start with this example.

## Long filenames

Only entries with a description set the position of the description column. A long name
without a description can use the whole row. Dotted lines connect names to descriptions
across wide gaps.

In this [monorepo example](../../examples/monorepo-files.d6s), both manifests are called
`package.json`. Give each a distinct node identifier and quote the shared filename.

![Monorepo layout](../../examples/monorepo-files.svg)

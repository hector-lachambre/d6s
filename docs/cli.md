# Command line

The `d6s` command checks and compiles diagrams, from a terminal or a CI job. Run `d6s --help` to list commands or `d6s build --help` to see the options for one command.

## Start a diagram

`d6s new` writes an editable example. Use the keyword of the [diagram type](kinds/README.md) as the first argument.

```sh
d6s new pyramid tests.d6s
d6s build tests.d6s
```

## Build and watch

`d6s build` writes one SVG per source. Add `--png` to write a PNG as well. Use `--out` to put the images in a separate folder. The compiler creates that folder if necessary.

```sh
d6s build tests.d6s --png --scale 3 --out images
d6s watch tests.d6s
```

| Option | Effect |
| --- | --- |
| `--interactive` | Also write an [interactive SVG](language.md#interactive-svg) for supported layouts. |
| `--scale 3` | Render three pixels per SVG unit in the PNG. The default is two. |
| `--theme dark` | Override the source theme. Accepts `light`, `dark` or a [theme file](language.md#themes). |
| `--recompose` | Compute the [layout](composition.md) again instead of reusing the lock file. |

## Check diagrams in CI

Use `check` to report errors without writing files. When you commit SVGs, add `--up-to-date` to fail the build if a drawing is missing or stale. Use the same compiler version locally and in CI.

```sh
d6s check tests.d6s
d6s check --up-to-date tests.d6s
```

## Compare revisions

Save both revisions of a supported diagram type as separate files. The following command writes `after.diff.svg` beside the second file. See [version comparison](versions.md) for supported types and change markers.

```sh
d6s diff before.d6s after.d6s
```

## Inspect the layout

For a diagram that supports a [grid](language.md#grid), print the chosen layout and paste the block into the source to place elements yourself.

```sh
d6s grid photo-sharing.d6s
```

## Find an icon

List the [built-in icons](language.md#icons) or search the AWS set by name.

```sh
d6s icons
d6s icons aws gateway
```

## Connect an editor

Configure an LSP client to launch `d6s lsp` over standard input and output for `.d6s` files. The [VS Code extension](../README.md#vs-code) configures this automatically.

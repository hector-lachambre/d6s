# Dependency graphs

A `dependency` graph shows which modules or packages import which others, and which of them are external.

![Editor packages](../../examples/editor-packages.svg)

```
dependency "Editor packages" [subtitle: "Arrows point to the packages each module imports"]

# Distinguish the editor's own packages from the external font library.
package desktop "Desktop"
package web "Web client"
package cli "CLI"
package editor "Editor core"
package export "Export"
package syntax "Parser"
package document "Document"
external fonts "Font metrics"

# Each arrow runs from the importer to the imported package.
desktop -> editor
web -> editor, export
cli -> export
editor -> syntax, document
export -> document, fonts

# The dashed dependency closes a cycle between document and editor.
document ..> editor
```

Each arrow points from a package to one it depends on. A badge counts distinct direct dependents.
Use `external` for third-party packages. A single dashed link (`a ..> b`) can close a cycle if a solid path already runs from b to a.
The compiler assigns rows by the longest path from an entry point, ignoring the dashed return.

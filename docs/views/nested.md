# Nested groups

Draw a frame around each node and its children. Siblings share a row or stack vertically when the row would be too wide. An icon, description and highlight work on any node.

Use [the tree syntax](../kinds/tree.md). Remove `view: nested` to see the same data in the default layout.

![Publishing permissions](../../examples/project-scopes.svg)

```
tree "Publishing permissions" [view: nested, subtitle: "Environments and release keys"]

# The nested view draws each child inside the scope that contains it.
node organisation "Organisation" [icon: people, description: "Open Atlas Foundation"] {
  node project "Project" [icon: folder, description: "Atlas viewer"] {
    node repository "Repository" [icon: repo, description: "Web application"] {
      node preview "Preview" [icon: browser, description: "Pull requests"]
      node release "Release environment" [icon: shield, description: "Production builds only", highlight]
    }
  }
}
```

Run `d6s new tree example.d6s --view nested` to start with this example.

# Nested scopes

A view of [tree](../kinds/tree.md). Create a source with `d6s new tree example.d6s --view nested`.

![Publishing permissions](../../examples/project-scopes.svg)

```
tree "Publishing permissions" [view: nested, subtitle: "Scope of the release key"]

scope organisation "Organisation" [icon: people, description: "Open Atlas Foundation"] {
  scope project "Project" [icon: folder, description: "Atlas viewer"] {
    scope repository "Repository" [icon: repo, description: "Web application"] {
      scope release "Release environment" [icon: shield, description: "Production builds only", highlight]
    }
  }
}
```

A scope holds the next scope between its braces. Use two to six levels with optional icons and descriptions.
A single chain makes each enclosing boundary unambiguous. For siblings, use a tree.

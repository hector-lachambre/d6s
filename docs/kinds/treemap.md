# Treemaps

A `treemap` shows the share of each part in a whole as a rectangle, such as the size of the modules in a bundle.

![JavaScript bundle size](../../examples/bundle-size.svg)

```
treemap "JavaScript bundle size" [unit: "KB", subtitle: "Compressed size by module"]

# Each rectangle's area represents one module's compressed size.
item editor    "Code editor"    [value: 312, highlight]
item charts    "Charts"         [value: 196]
item runtime   "Runtime"        [value: 137]
item rendering "Rendering"      [value: 114]
item search    "Search"         [value: 92]
item maps      "Source maps"    [value: 68]
item icons     "Icons"          [value: 42]
item locales   "Translations"   [value: 39]
```

Each rectangle occupies a share of the total. The compiler sorts items by decreasing value and groups them
into strips to keep the rectangles close to square. Ties keep their source order.

Use the same `item` syntax as [bar charts](bar.md) with strictly positive values. An optional `unit` follows
each value. Use `highlight` on at most one item. The percentages are rounded independently.

If a label cannot fit, its name and value move below the plot. A number identifies the rectangle when
there is room. At a small scale a tiny rectangle may be invisible. Use a bar chart to compare small values.

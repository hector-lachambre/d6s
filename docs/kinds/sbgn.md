# SBGN process description

![Process notation](../../examples/abstract-reactions.svg)

```
sbgn "Process notation" [subtitle: "Abstract species, association and separation"]

compartment region "Compartment 1"
species a "A"
species b "B"
process combine "Association"
species ab "AB" [highlight]
species m "M"
process separate "Separation"
species c "C"
species d "D"

a, b -> combine
combine -> ab
ab -> separate
m ..> separate
separate -> c, d
```

Use a single named compartment. A solid arrow into a process consumes a species, and a solid arrow out produces one.
A dashed source arrow (`..>`) denotes modulation and renders with an open circle. Use `<->` for a reversible arc.
Use `empty` for a source or sink. The drawing supports acyclic layouts of this process description subset. It does not import SBGN-ML.

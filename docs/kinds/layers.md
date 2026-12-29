# Layer diagrams

A `layers` diagram shows what a system stands on: each layer uses the one under it.

| Kind | Elements | Composition |
|---|---|---|
| `layers` | `component`, in a `layer` or an `across` | Layers on top of each other, in the order of the source, and one or two beside them all |

![Application platform](../../examples/application-platform.svg)

```
layers "Application platform"

layer applications {
  component shop "Web shop" [icon: shop]
  component office "Back office" [icon: dashboard]
}

layer shared "Shared services" [highlight, description: "One team, one contract"] {
  component identity [icon: person]
  component payments [icon: card]
  component search [icon: search]
}

layer runtime { component kubernetes  component mesh "Service mesh" }

layer system "Operating system"

across observability { component metrics  component logs  component traces }
```

| Statement | Meaning |
|---|---|
| `layer runtime "Runtime" { … }` | A layer, from the top one to the lowest one. Without components, its name takes the whole width |
| `component search "Search"` | What a layer is made of, from left to right |
| `across security "Security" { … }` | What concerns every layer: it stands beside them, over their whole height |

Layers, shared blocks and components accept `description` and `highlight`.
Each component can have its own `icon`, even when its neighbours have none.

The components share the width of their layer, so two layers with as many components have the same columns. A row holds up to six of
them, and a longer list takes several rows of close lengths. Up to two `across` stand on the right, in the order of the source.
Their components follow their title, one under the other: they belong to no layer in particular.

With `numbered`, each layer gets its number, from the lowest one:

![The seven layers of the OSI model](../../examples/network-model.svg)

The order of the source decides where everything goes: a stack has no links, no groups and no `grid`.
Another example has wrapped rows and two `across`: [meter-firmware](../../examples/meter-firmware.svg).

See [station usage surveys](../../examples/survey-quality.d6s) for a [Bronze, Silver and Gold example](../../examples/survey-quality.svg) with ordinary layers.

## Views

- [`view: columns`](../views/columns.md) for layer columns.

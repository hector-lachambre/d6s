# Donut charts

A `donut` chart shows how much each item contributes to a total. The first sector starts at the top.
The others follow clockwise in source order. The small rings in the key show the position of each sector.

![Storage by file type](../../examples/media-storage.svg)

```
donut "Storage by file type" [subtitle: "Media library", unit: "GB"]

# Use the size in GB for each slice. The chart derives each share of the total.
item video     "Video"      [value: 540, highlight]
item originals "Raw photos" [value: 300]
item audio     "Audio"      [value: 180]
item exports   "Exports"    [value: 120]
item previews  "Previews"   [value: 60]
```

Each `item` has a name, an optional title and a non-negative `value`. Write up to 12 digits before the
decimal point and six after it. Zero stays in the key and has no sector. At least one value must be positive.
One item can have a `highlight`.

The centre shows the exact total and the optional `unit`. The key shows the original quantities and their
shares rounded independently to one decimal place, so the percentages may not add up to 100%.
Use [`bar`](bar.md) with the same items to compare similar or very small values.

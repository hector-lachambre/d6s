# Scatter plots

A `scatter` plot places each item by two measurements, to show how one varies with the other.

![Electric bicycle range](../../examples/bicycle-range.svg)

```
scatter "Electric bicycle range" [subtitle: "Battery capacity and measured range on the same route"]

# The first axis is horizontal. The second is vertical.
axis capacity "Battery capacity (Wh)"
axis distance "Range (km)"

# Each point pairs two measurements from one bicycle.
point a [capacity: 180, distance: 19]
point b [capacity: 220, distance: 29]
point c [capacity: 250, distance: 24]
point d [capacity: 280, distance: 40]
point e [capacity: 315, distance: 35]
point f [capacity: 345, distance: 52]
point g [capacity: 390, distance: 38]
point h [capacity: 420, distance: 59]
point city "City edition" [capacity: 450, distance: 78, highlight]
point i [capacity: 475, distance: 51]
point j [capacity: 510, distance: 70]
point k [capacity: 555, distance: 62]
point l [capacity: 610, distance: 76]
point m [capacity: 635, distance: 83]
point n [capacity: 690, distance: 89]
```

The first axis runs horizontally and the second vertically. Include units in the axis titles.
Each point needs a non-negative coordinate on each axis. Both scales start at zero.
Use `highlight` to identify one observation by name and value. Hover to inspect coordinates.
Coincident observations share a marker. The compiler never moves points apart.

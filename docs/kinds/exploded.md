# Exploded view

![Pocket console](../../examples/pocket-console.svg)

```
exploded "Pocket console" [subtitle: "Enclosure and internal assemblies"]

part base "Rear shell" [width: 18, depth: 10, thickness: 2, surface: vent, description: "Air intake and lower enclosure"]
part board "Logic board" [width: 16, depth: 8, thickness: 1, surface: chips, highlight, description: "Processor, memory and connectors"]
part panel "Display" [width: 13, depth: 7, thickness: 1, surface: glass, description: "LCD and backlight"]
part bezel "Front panel" [width: 18, depth: 10, thickness: 1, surface: controls, description: "Screen window and buttons"]
```

List two to five parts from bottom to top. Width, depth and thickness use the same relative unit, from 1 to 100.
Parts share a centre. Vertical clearance is automatic. Optional surface details are schematic.
Choose plain, vent, chips, glass or controls.

# Radar charts

A `radar` chart compares a few profiles on the same set of measurements, with one axis for each.

![Camera profiles](../../examples/camera-profiles.svg)

```
radar "Camera profiles" [subtitle: "Illustrative scores from 0 to 100. Higher is better."]

# Axis order determines which measurements sit next to each other.
axis detail
axis speed
axis battery
axis portability
axis stability

# Each series gives one camera's score on every axis.
series studio [detail: 97, speed: 58, battery: 62, portability: 30, stability: 80]
series travel [detail: 72, speed: 74, battery: 88, portability: 94, stability: 66, highlight]
series sport  [detail: 64, speed: 96, battery: 54, portability: 68, stability: 92]
```

Declare three to five axes with `axis name "Title"`. The first points up and the others follow clockwise.
Each of the five rings represents a step of 20 points.

Write one to five profiles with `series name "Title"`. Each profile needs a score between 0 and 100 on
every axis. Use the axis names as option names, in any order. Keep the same scale for every measurement.

The table gives the exact scores, including coincident points. The line above each column identifies
the profile. A single profile has a light fill and marked vertices. With several profiles,
use `highlight` to apply those marks and the accent colour to one of them.

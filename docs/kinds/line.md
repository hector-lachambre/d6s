# Line charts

A `line` chart shows how one or more quantities change over time.

![Regional train ridership](../../examples/train-ridership.svg)

```
line "Regional train ridership" [subtitle: "Average weekday passengers by route"]

# Declare the months in the order they appear on the horizontal axis.
period jan "Jan"
period feb "Feb"
period mar "Mar"
period apr "Apr"
period may "May"
period jun "Jun"
period jul "Jul"
period aug "Aug"

# Each route uses the same month identifiers to align its values.
series coast "Coastal" [jan: 18000, feb: 24000, mar: 21000, apr: 32000, may: 37000, jun: 35000, jul: 49000, aug: 54000, highlight]
series valley "Valley" [jan: 28000, feb: 30000, mar: 27000, apr: 24000, may: 31000, jun: 39000, jul: 35000, aug: 41000]
series lakes "Lakes" [jan: 9000, feb: 13000, mar: 11000, apr: 19000, may: 16000, jun: 21000, jul: 22000, aug: 27000]
```

Declare at least two periods in order and one to five series. Periods are equally spaced.
A series needs one non-negative value per period. Use `highlight` on at most one series.
The vertical scale starts at zero. The compiler joins observations with straight segments.
Hover over a marker to read its exact value.

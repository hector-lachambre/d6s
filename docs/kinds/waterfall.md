# Waterfall charts

A `waterfall` chart shows how gains and losses lead from a first total to the last one.

![Library collection](../../examples/library-collection.svg)

```
waterfall "Library collection" [subtitle: "Books in circulation during the spring term"]

# Start from the January count. Enter both gains and losses as positive amounts.
start january "January" [value: 1240]
gain purchases "Purchases" [value: 420, highlight]
gain donations "Donations" [value: 210]
loss repairs "Repairs" [value: 165]
loss withdrawn "Withdrawn" [value: 135]

# The compiler calculates the closing balance from the preceding changes.
total june "June"
```

Give the starting quantity with `start`. Add a `gain` or subtract a `loss` using an unsigned value.
A `total` shows the exact balance. Finish with one and insert intermediate totals where useful.
The running balance must stay at or above zero. Values share the optional `unit`.

A change shorter than two pixels at the original scale is marked with a horizontal rule at its new balance.

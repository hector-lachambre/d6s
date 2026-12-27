# Unit grids

![Release checks](../../examples/release-checks.svg)

```
unit-grid "Release checks" [subtitle: "One cell per automated check"]

item passed "Checks passed" [value: 73, highlight]
```

Use one `item` with a whole number from 0 to 100. Each cell represents one unit.
Cells fill from left to right, starting on the top row. Use `highlight` to mark the last filled cell.

For other totals, use a [bar chart](bar.md) to compare the counts or a [donut chart](donut.md) for a breakdown.
The compiler never converts fractional values into whole cells.

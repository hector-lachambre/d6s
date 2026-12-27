# Bar charts

A `bar` chart compares quantities from a common baseline of zero. The longest bar fills its track.

![API response times](../../examples/api-response-times.svg)

```
bar "API response times" [subtitle: "95th percentile by endpoint over the last 24 hours", unit: "ms"]

# List endpoints from slowest to fastest. The highlight marks the highest p95.
item checkout  "Place order"      [value: 342, highlight]
item search    "Search products"  [value: 186]
item cart      "Update cart"      [value: 148]
item reviews   "List reviews"     [value: 122]
item inventory "Check stock"      [value: 93]
item profile   "Load profile"     [value: 67]
```

Write one `item` per row. The name starts with a lowercase letter. To display a year, use
`item year-2026 "2026" [value: 12.5]`. Without a title, d6s derives one from the name.

Each `value` is a non-negative number with up to 12 digits before the decimal point and six after it.
Use a point in the source even with `language: fr`. A zero leaves the track empty.
A bar narrower than one pixel may be invisible at the chosen scale. Its value is always printed.
The optional `unit` follows each value. One item can have a `highlight`.

Rows follow the source order. To show each item as a share of a total, change `bar` to [`donut`](donut.md).

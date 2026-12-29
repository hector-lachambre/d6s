# Traceability diagrams

A `traceability` diagram follows each record or requirement from its origin to what is made of it, and shows the missing links.

![Retail data lineage](../../examples/data-lineage.svg)

```
traceability "Retail data lineage" [subtitle: "Source records, transformations and downstream reports"]

# Define each record, transformation and report once within its stage.
stage origin "Source" {
  item src-orders "Order lines"
  item src-refunds "Refunds"
  item src-visits "Page views"
}
stage model "Model" {
  item net-sales "Net revenue"
  item web-sessions "Store traffic"
}
stage output "Report" {
  item daily "Daily sales"
  item summary "Store overview"
}

# Traces reuse items to show how several inputs feed the same report.
trace purchases "Purchases" [items: src-orders, net-sales, daily]
trace returns "Returns" [highlight, items: src-refunds, net-sales, daily]
trace acquisition "Acquisition" [items: src-visits, web-sessions, summary]

# The refund rate connects a source directly to the overview.
trace rate "Refund rate" [items: src-refunds, summary]
```

Each stage contains the records available in that column. A trace lists one or more
item identifiers in stage order. Each identifier may appear in several traces.
Omit an item to leave a visible gap. Arrows join adjacent records only, so a missing
link cannot imply continuity. Use a separate trace for each alternative path.
Declare at least two stages and reference each item at least once.

## Views

- [`view: table`](../views/table.md) for trace table.

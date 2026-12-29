# Fishbone diagrams

A `fishbone` diagram, or Ishikawa diagram, sorts the possible causes of a problem into categories.

![Dispatch delays](../../examples/dispatch-delays.svg)

```
fishbone "Dispatch delays" [subtitle: "Orders received before the 4 pm cut-off"]

# Name the outcome under investigation once.
effect result "Late dispatch"

# Group possible causes by category. Equipment is the focus of this review.
category picking "Picking" {
  cause aisles "Long walking routes"
  cause bins "Unlabelled bins"
}
category staff "Staffing" {
  cause shift "Shift handover"
  cause rotation "New starters"
}
category equipment "Equipment" [highlight] {
  cause printer "Printer queue"
  cause scanner "Shared scanners"
  cause stock "Label supply"
}
category packing "Packing" {
  cause boxes "Missing cartons"
  cause check "Manual checks"
}
category transport "Transport" {
  cause dock "Occupied dock"
  cause truck "Early collection"
}
category software "Software" {
  cause sync "Stock updates"
  cause batch "Batch processing"
}
```

Declare one effect and one or more categories. Write each possible cause inside its category.
Categories alternate above and below the spine. Use a highlight to mark the category under investigation.
The order of causes does not imply a ranking.

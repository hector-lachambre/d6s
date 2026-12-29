# Cycle diagrams

A `loop` diagram shows stages that repeat, such as a release cycle, with the last one leading back to the first.

![Release cycle](../../examples/delivery-cycle.svg)

```
loop "Release cycle" [subtitle: "From planning to production feedback"]

# List stations in cycle order. Review leads back to planning automatically.
station plan "Plan"
station build "Build"
station test "Test"
station deploy "Deploy" [highlight]
station observe "Observe"
station review "Review"
```

List three to eight stations in clockwise order. The last station leads back to the first.
Highlight one station to mark the current step.

## Shared record

Add one optional hub when each station updates the same record. The hub takes the highlight
and each station gains a dashed arrow to it.

![Field observations](../../examples/field-feedback.svg)

```
loop "Field observations" [subtitle: "Each survey updates the same record"]

# The hub is the journal shared by every station in the cycle.
hub record "Field journal"

# Station order follows one round of fieldwork.
station plan "Plan a route"
station observe "Identify species"
station collect "Take notes"
station review "Review sightings"
station compare "Compare seasons"
station revise "Update the map"
```

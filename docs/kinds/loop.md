# Cycle

![Release cycle](../../examples/delivery-cycle.svg)

```
loop "Release cycle" [subtitle: "From planning to production feedback"]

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

hub record "Field journal"
station plan "Plan a route"
station observe "Identify species"
station collect "Take notes"
station review "Review sightings"
station compare "Compare seasons"
station revise "Update the map"
```

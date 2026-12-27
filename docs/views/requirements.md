# Requirement traceability

A view of [traceability](../kinds/traceability.md). Create a source with `d6s new traceability example.d6s --view requirements`.

![Ticket reservations](../../examples/ticket-requirements.svg)

```
traceability "Ticket reservations" [view: requirements, subtitle: "Coverage of the booking rules"]

source policy "Booking policy, section 4"
source audit "Audit checklist, item 7"
design seat "Seat allocation"
design ledger "Payment journal"
test parallel "Concurrent requests"
test retry "Duplicate callback"

requirement r01 "Reserve a seat only once" [source: policy, design: seat, test: parallel]
requirement r02 "Record each payment once" [source: audit, design: ledger, test: retry]
requirement r03 "Release a seat after ten minutes" [source: policy, design: seat]
requirement r04 "Keep a cancellation receipt" [source: audit]
```

Each requirement references one declared source. A design element and a verification test are optional.
Use every declared source, design and test in at least one row. Missing links are shown explicitly. A linked test records coverage, not a passing result.
Identifiers stay visible so reviewers can follow the same item across rows.

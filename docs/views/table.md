# Trace table

Show the identifier and title of each trace, followed by one column per stage. A gap stays visible. Reuse this layout for lineage, release checks or other records with at least two stages.

Use [the traceability syntax](../kinds/traceability.md). Remove `view: table` to see the same data in the default layout.

![Ticket reservations](../../examples/ticket-requirements.svg)

```
traceability "Ticket reservations" [view: table, subtitle: "Coverage of the booking rules"]

stage origin "Source" {
  item policy "Booking policy, section 4"
  item audit "Audit checklist, item 7"
}
stage design "Design" {
  item seat "Seat allocation"
  item ledger "Payment journal"
}
stage test "Verification" {
  item parallel "Concurrent requests"
  item retry "Duplicate callback"
}

trace r01 "Reserve a seat only once" [items: policy, seat, parallel]
trace r02 "Record each payment once" [items: audit, ledger, retry]
trace r03 "Release a seat after ten minutes" [items: policy, seat]
trace r04 "Keep a cancellation receipt" [items: audit]
```

Run `d6s new traceability example.d6s --view table` to start with this example.

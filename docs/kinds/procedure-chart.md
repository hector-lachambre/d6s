# Procedure chart

![Travel claim](../../examples/travel-claim.svg)

```
procedure-chart "Travel claim" [subtitle: "Receipt and approval of an expense form"]

document claim "Expense form"
office staff "Employee"
office manager "Manager"
office pay "Accounts"

action create "Completes form" [office: staff, kind: origin, state: "Form created"]
action send "Submits claim" [office: staff, kind: move, state: "Sent for review"]
action check "Checks receipts" [office: manager, kind: inspection, state: "Receipts verified"]
action sign "Signs claim" [office: manager, kind: operation, state: "Approved"]
action pass "Forwards form" [office: manager, kind: move, state: "Sent for payment"]
action wait "Waits for payment run" [office: pay, kind: delay, state: "Pending", highlight]
action file "Archives form" [office: pay, kind: file, state: "Filed"]
```

Follow one document through named offices. Each action describes the work, its office and the resulting document state.
Begin with `origin` and use `move` immediately before a transfer. End with `file` or `destroy`.
A diamond means inspection. A D-shaped symbol marks a delay.

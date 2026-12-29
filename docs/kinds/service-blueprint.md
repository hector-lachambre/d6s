# Service blueprints

A `service-blueprint` shows what a customer does at each stage of a service, and the work behind it that they do not see.

![Click and collect](../../examples/click-and-collect.svg)

```
service-blueprint "Click and collect" [subtitle: "From product selection to collection at the counter"]

# Each stage ties a customer action to the visible response and internal work.
stage select "Select" [customer: "Choose an item", frontstage: "Show availability", backstage: "Look up stock", support: "Inventory index"]
stage pay "Pay" [customer: "Confirm the order", frontstage: "Send a receipt", backstage: "Reserve the item", support: "Payment provider"]
stage prepare "Prepare" [customer: "Check progress", frontstage: "Show order status", backstage: "Pack the item", support: "Picking queue", highlight]
stage collect "Collect" [customer: "Show the code", frontstage: "Hand over the order", backstage: "Close the order", support: "Order register"]
```

For each stage, describe the customer action, the visible frontstage response and the backstage work.
A stronger rule separates visible from internal work. Add the optional support process where it applies.

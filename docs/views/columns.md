# Layer columns

Read layers from left to right. Each layer holds its components in a column. Each `across` block spans the columns in a row below them. Layer descriptions, icons, numbering and the highlight carry over.

Use [the layers syntax](../kinds/layers.md). Remove `view: columns` to see the same data in the default layout.

![Station operations](../../examples/station-data-stack.svg)

```
layers "Station operations" [view: columns, subtitle: "Passenger information platform"]

# The columns view places layers side by side in declaration order.
layer sources "Sources" {
  component gates "Ticket gates" [icon: gateway]
  component sensors "Sensors" [icon: activity]
}
layer ingest "Ingestion" {
  component events "Event broker" [icon: queue]
}
layer storage "Storage" {
  component history "Data lake" [icon: bucket]
  component live "Live store" [icon: store, highlight]
}
layer serving "Serving" {
  component query "Query API" [icon: code]
}
layer display "Display" {
  component boards "Departure boards" [icon: dashboard]
  component mobile "Mobile app" [icon: mobile]
}

# Shared services apply across the columns.
across shared "Shared services" {
  component orchestration "Orchestration" [description: "Job scheduling and retries", icon: pipeline]
  component identity "Identity" [description: "Accounts and roles", icon: shield]
  component metrics "Observability" [description: "Metrics, logs and traces", icon: chart]
}
```

Run `d6s new layers example.d6s --view columns` to start with this example.

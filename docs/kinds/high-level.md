# High-level architecture

![Station operations](../../examples/station-data-stack.svg)

```
high-level "Station operations" [subtitle: "Passenger information platform"]

stage sources "Sources" {
  component gates "Ticket gates" [icon: gateway]
  component sensors "Sensors" [icon: activity]
}
stage ingest "Ingestion" {
  component events "Event broker" [icon: queue]
}
stage storage "Storage" {
  component history "Data lake" [icon: bucket]
  component live "Live store" [icon: store, highlight]
}
stage serving "Serving" {
  component query "Query API" [icon: code]
}
stage display "Display" {
  component boards "Departure boards" [icon: dashboard]
  component mobile "Mobile app" [icon: mobile]
}

capability orchestration "Orchestration" [description: "Job scheduling and retries", icon: pipeline]
capability identity "Identity" [description: "Service accounts and role assignments", icon: shield]
capability metrics "Observability" [description: "Metrics, logs and traces", icon: chart]
```

Each stage groups components in the order that data moves through the stack.
Capabilities span all stages. Use an icon or a description to distinguish components.
This view describes stage order and shared services. Use a deployment diagram for network paths.

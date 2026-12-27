# Data flow

![Station occupancy](../../examples/sensor-data-flow.svg)

```
data-flow "Station occupancy" [subtitle: "From passenger counts to the daily report"]

lane ops "Operations"
lane engineering "Engineering"
lane analysts "Analysts"

stage collect "Collect" {
  task approve "Register sensors" [lane: ops, tool: "Device registry", output: "IDs"]
  task receive "Receive counts" [lane: engineering, tool: "Broker", input: "IDs", output: "JSON"]
}
stage clean "Validate" {
  task check "Filter duplicates" [lane: engineering, tool: "Stream job", input: "JSON", output: "Parquet", highlight]
}
stage model "Aggregate" {
  task sum "Count by hour" [lane: engineering, tool: "SQL", input: "Parquet", output: "Hourly"]
  task audit "Check totals" [lane: analysts, tool: "Notebook", input: "Hourly", output: "Report"]
}
stage share "Publish" {
  task publish "Send summary" [lane: analysts, tool: "Scheduler", input: "Report", output: "PDF"]
}
approve -> receive
receive -> check
check -> sum
sum -> audit
audit -> publish
```

Use a lane for each owner and a stage for each phase. A task occupies one cell.
Link adjacent tasks horizontally or vertically. Each link carries the output of the first task to the matching input of the next task.
A task can start or end the flow with just one format.

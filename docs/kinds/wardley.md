# Wardley maps

A `wardley` map places the components that meet a need by their visibility to the user and their stage of evolution.

![Rail journey planning](../../examples/rail-planning.svg)

```
wardley "Rail journey planning" [subtitle: "From the passenger need to the underlying services"]

# Assign each component a stage of evolution, from genesis to commodity.
component trip "Plan a trip" [stage: product]
component routes "Route search" [stage: custom, evolving]
component times "Timetables" [stage: product]
component access "Accessibility" [stage: genesis]
component booking "Seat inventory" [stage: custom]
component data "Open data" [stage: commodity]
component cloud "Compute" [stage: commodity]

# Follow dependencies from the passenger's goal to the supporting services.
trip -> routes, times
routes -> access, booking
times -> data
booking, data -> cloud
```

An arrow points from a need to a component it relies on. Dependency depth determines vertical position.
The four evolution stages are `genesis`, `custom`, `product` and `commodity`. The order inside a band follows declarations.
Use `evolving` to show movement toward the next stage. Dependencies must be acyclic.

# Schedule network

![Exhibition opening](../../examples/exhibition-schedule.svg)

```
schedule-network "Exhibition opening" [subtitle: "Finish-to-start dependencies in days", unit: "d"]

task brief "Brief" [duration: 1]
task artwork "Artwork" [duration: 4]
task permits "Permits" [duration: 2]
task print "Printing" [duration: 1.5]
task delivery "Delivery" [duration: 2]
task install "Installation" [duration: 1]
task open "Opening" [duration: 0.5]

brief -> artwork, permits
artwork -> print
permits -> delivery
print, delivery -> install
install -> open
```

Use two to eight tasks in one connected acyclic network with up to twelve links and five ranks.
Each arrow is a finish-to-start dependency. Use one shared lowercase unit and positive durations with up to six decimal places.
ES and EF are the earliest start and finish. LS and LF are the latest. Total float (TF) is LS minus ES.
A critical edge connects two zero-float tasks when the first finishes exactly as the next starts. All tied critical paths are shown.
No calendar, resource constraints or lags are inferred.

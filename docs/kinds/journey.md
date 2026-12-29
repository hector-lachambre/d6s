# User journey maps

A `journey` map follows a person through the stages of an experience: what they do, where they do it and how they feel.

![Taking the night train](../../examples/rail-journey.svg)

```
journey "Taking the night train" [subtitle: "A first-time passenger travelling with a bicycle"]

# Each stage records the passenger's action, point of contact and mood.
stage plan "Plan" [feeling: 4, action: "Compare departures", touchpoint: "Journey planner"]
stage book "Book" [feeling: 2, action: "Find a bicycle space", touchpoint: "Booking form", highlight]
stage station "Arrive" [feeling: 3, action: "Locate the platform", touchpoint: "Departure board"]
stage board "Board" [feeling: 4, action: "Stow the bicycle", touchpoint: "Train crew"]
stage travel "Travel" [feeling: 5, action: "Settle into the cabin", touchpoint: "Sleeper cabin"]
```

Each stage needs an action, a touchpoint and a feeling from 1 (very negative) to 5 (very positive).
Stages follow the source order. The line connects the ratings without interpolation between stages.
Use `highlight` to call out one stage.

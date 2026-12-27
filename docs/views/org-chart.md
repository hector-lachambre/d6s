# Organisation chart

A view of [tree](../kinds/tree.md). Create a source with `d6s new tree example.d6s --view org-chart`.

![Festival production](../../examples/festival-teams.svg)

```
tree "Festival production" [view: org-chart, subtitle: "Responsibilities and contact routes"]

owner office "Festival director" [contact: "#production", description: "Programme and budget", highlight] {
  owner artists "Artists" [contact: "#artists", description: "Bookings and contracts"] {
    owner music "Music lead" [contact: "#music", description: "Concerts"]
    owner theatre "Theatre lead" [contact: "#theatre", description: "Performances"]
  }
  owner venue "Venue manager" [contact: "#venue", description: "Site operations"] {
    owner stage "Stage manager" [contact: "#stage", description: "Stage changes"]
    owner sound "Sound lead" [contact: "#audio", description: "Audio production"]
  }
  owner public "Audience team" [contact: "#audience", description: "Visitor services"] {
    owner tickets "Box office" [contact: "#tickets", description: "Reservations"]
    owner access "Access lead" [description: "Accessibility", vacant]
  }
}
```

Declare one owner at the top. Put direct reports in the owner's block.
The description names the responsibility. Use `contact` for the preferred route, or `vacant` for an unfilled position.
Every level shares one horizontal line and each manager has a separate reporting bus.

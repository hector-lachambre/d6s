# Organisation chart

Place the root at the top. In wide charts, reports stack under each team lead. Indentation shows the reporting level. Nodes can represent people, components or work items. Add a description for responsibilities or a contact.

Use [the tree syntax](../kinds/tree.md). Remove `view: org-chart` to see the same data in the default layout.

![Festival production](../../examples/festival-teams.svg)

```
tree "Festival production" [view: org-chart, subtitle: "Responsibilities and contact routes"]

# Nest teams under their leads. Put contact channels in the descriptions.
node office "Festival director" [description: "Programme · #production", highlight] {
  node artists "Artists" [description: "Bookings · #artists"] {
    node music "Music lead" [description: "Concerts · #music"]
    node theatre "Theatre lead" [description: "Performances · #theatre"]
  }
  node venue "Venue manager" [description: "Site operations · #venue"] {
    node stage "Stage manager" [description: "Setup · #stage"]
    node sound "Sound lead" [description: "Sound · #audio"]
  }
  node public "Audience team" [description: "Visitors · #audience"] {
    node tickets "Box office" [description: "Reservations · #tickets"]
    node access "Access lead" [description: "Vacant"]
  }
}
```

Run `d6s new tree example.d6s --view org-chart` to start with this example.

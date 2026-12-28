# Process steps

Follow the arrows from one step or event to the next. Short workflows run from left to right with one row per owner. Long workflows run from top to bottom when a column per owner takes less space. Use the default layout for branches, cycles and phases.

Use [the swimlane syntax](../kinds/swimlane.md). Remove `view: process` to see the same data in the default layout.

![Journal publication](../../examples/journal-publication.svg)

```
swimlane "Journal publication" [view: process, subtitle: "Editorial handoffs from submission to release"]

# Group steps by their owner, even when a role acts more than once.
lane author "Author" [icon: person] {
  step submit "Submit" [description: "Manuscript"]
  step amend "Revise" [description: "Final copy"]
}
lane editor "Editor" [icon: edit] {
  step review "Review" [description: "Decision"]
  step approve "Approve" [description: "Signed proof"]
}
lane production "Production" [icon: people] {
  step compose "Typeset" [description: "Page proofs", highlight]
  step release "Publish" [description: "Article"]
}

# The chain determines the sequence of handoffs in the process view.
submit -> review -> amend -> compose -> approve -> release
```

Run `d6s new swimlane example.d6s --view process` to start with this example.

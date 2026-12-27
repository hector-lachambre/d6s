# Business process

A view of [swimlane](../kinds/swimlane.md). Create a source with `d6s new swimlane example.d6s --view process`.

![Journal publication](../../examples/journal-publication.svg)

```
swimlane "Journal publication" [view: process, subtitle: "Editorial handoffs from submission to release"]

lane author "Author"
lane editor "Editor"
lane production "Production"

step submit "Submit" [lane: author, tool: "Portal", output: "Manuscript"]
step review "Review" [lane: editor, tool: "Review form", output: "Decision"]
step amend "Revise" [lane: author, tool: "Text editor", output: "Final copy"]
step compose "Typeset" [lane: production, tool: "Layout editor", output: "Page proofs", highlight]
step approve "Approve" [lane: editor, tool: "Proof viewer", output: "Signed proof"]
step release "Publish" [lane: production, tool: "Repository", output: "Article"]
```

Declare lanes in vertical order. Each step belongs to one lane and names the tool and output of that step.
The arrows follow declaration order. Use a flowchart when a decision changes the sequence.

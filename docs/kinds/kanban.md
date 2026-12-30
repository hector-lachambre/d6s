# Kanban boards

A `kanban` board shows the work of a team as cards, with one column for each stage.

![Field guide publication](../../examples/publication-board.svg)

```
kanban "Field guide publication" [subtitle: "Editorial work for the autumn edition"]

# Each column holds the cards currently at that stage of publication.
column queue "Backlog" {
  card cover "Sketch the cover" [description: "Illustration"]
  card index "Build the index" [description: "Editing"]
  card photos "Choose field photos" [description: "Photography"]
}

# Editing and review each allow two cards in progress.
column editing "Editing" [limit: 2] {
  card text "Check species names" [highlight, description: "Botany"]
  card captions "Review captions" [description: "Photography"]
}
column review "Review" [limit: 2] {
  card rights "Clear image rights" [state: blocked, description: "Missing licence"]
  card maps "Confirm trail maps" [state: waiting, description: "Park office"]
}
column finished "Published" {
  card intro "Introduction" [state: done]
  card glossary "Glossary" [state: done]
}
```

Write a column for each state and put the cards inside braces. A column can be empty.
Its header shows the count and optional work in progress limit. Exceeding the limit is visible on the board.
A card can be marked `blocked`, `waiting` or `done`. The status icon and label appear above the description, which can name the owner or explain a delay.

The optional `blocked` theme colour defaults to `removed` and needs a contrast of at least 4.5:1 against `canvas`. If the contrast against the card background is lower than 4.5:1, the icon and label use the card title colour.

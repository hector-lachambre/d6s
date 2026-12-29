# Flowcharts

A `flowchart` shows the steps and the decisions of a process, from one event to another.

| Kind | Elements | Composition |
|---|---|---|
| `flowchart` | `step`, `decision`, `event`, `store`, `person`, `external` | A main path that goes down or folds, and never climbs |

![Life of a support ticket](../../examples/ticket.svg)

```
flowchart "Life of a support ticket"

# Declare the two decisions alongside the actions they control.
event opened
step triage [description: "priority and owner", icon: mail]
decision known "Known problem?"
step article "Send the article" [icon: file]
step investigate [highlight, description: "logs, traces, reproduction", icon: function]
decision fixable "Fix needed?"
step fix "Ship a fix" [icon: pipeline]
event closed

# Known problems go straight to an article. Other tickets need investigation.
opened      -> triage
triage      -> known
known       -> article     "yes"
known       -> investigate "no"
investigate -> fixable

# A second decision determines whether a fix is required before closing.
fixable     -> fix         "yes"
fixable     -> closed      "no"
fix         -> closed
article     -> closed
```

The main path is the longest one, and it runs as straight as it can: a step that leads back stands beside it, as in
[a refund request](../../examples/refund-request.svg). An end that several branches reach stands after all of them, in the middle
or in line with the main path. The answer of a decision is written where its branch leaves.

Each corner of a decision has a single line. A step that leads back to it takes a free corner, or joins the link that already
comes in: only links with a text of their own, or more than three answers, can make two lines share a side.

## Views

- [`view: steps`](../views/steps.md) for numbered steps.

## Display width

The automatic layout keeps short chains on one row when they fit. Use `[target-width: 800]` to provide the
available width in CSS pixels. The compiler favours layouts that keep standard link labels at 12 px or larger.
This is a preference. It does not resize the SVG or override an explicit grid. Changing the width invalidates
the saved composition. Omit this option when using a named view.

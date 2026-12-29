# Matrix diagrams

A `matrix` crosses two lists and says what links them, such as the responsibilities of each team for each task.

![Release responsibilities](../../examples/release-ownership.svg)

```
matrix "Release responsibilities" [subtitle: "Who prepares, reviews and approves each change"]

# Teams form the columns and release tasks form the rows.
column product "Product"
column engineering "Engineering"
column qa "Quality"
column ops "Operations" [highlight]

row scope "Define scope"
row build "Build package"
row verify "Acceptance tests"
row deploy "Deploy release"
row monitor "Monitor rollout"

# Each link labels a cell with the team's responsibility for that task.
scope -> product "Approves"
scope -> engineering, qa "Reviews"
build -> engineering "Prepares"
build -> ops "Reviews"
verify -> engineering "Reviews"
verify -> qa "Prepares"
verify -> product "Approves"
deploy -> engineering "Approves"
deploy -> ops "Prepares"
monitor -> engineering, qa "Reviews"
monitor -> ops "Prepares"
```

Declare rows and columns in reading order. An arrow from a row to a column supplies
the cell value. Use a list of rows or columns to repeat a value. Each pair accepts one assignment.
Use `icon` on a row, column or assignment, for example `build -> engineering "Ready" [icon: check]`.
A cell can also contain just an icon, as in `verify -> qa [icon: eye]`.
Use `icon: none` to remove an icon from a labelled cell. See the [icon catalogue](../language.md).
An empty cell has a short line. Highlight one column to follow it across rows.

For a compatibility matrix, use formats as rows, clients as columns and labels such as
`"Native"`, `"Adapter"` and `"Unsupported"`. Empty cells mean unspecified.

## Views

- [`view: badges`](../views/badges.md) for matrix badges.

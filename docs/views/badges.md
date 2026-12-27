# Matrix badges

Size each badge to its content. A row, column or individual assignment can have an icon. Use text, an icon, or both for a cell. A dash means no value was supplied. The words, symbols and permissions in this example are chosen by its author.

Use [the matrix syntax](../kinds/matrix.md). Remove `view: badges` to see the same data in the default layout.

![Research data access](../../examples/research-access.svg)

```
matrix "Research data access" [view: badges, subtitle: "Permissions by team and dataset"]

# Choose header icons independently for teams and datasets.
column admin "Administrators" [icon: shield]
column curator "Curators" [icon: folder]
column analyst "Analysts" [icon: chart, highlight]
column guest "Visitors" [icon: globe]

row originals "Original files" [icon: file]
row clean "Prepared data" [icon: store]
row catalog "Catalogue" [icon: repo]
row lab "Notebooks" [icon: code]
row public "Public extracts" [icon: external]

# A single link can give several datasets the same permission badge.
originals, clean, catalog, lab, public -> admin "Full" [icon: key]
originals -> curator "Read" [icon: eye]
clean, catalog, lab, public -> curator "Write" [icon: edit]
clean, catalog, public -> analyst "Read" [icon: eye]
lab -> analyst "Write" [icon: edit]
public -> guest "Read" [icon: eye]

# Set an explicit denial for restricted files.
originals -> analyst, guest "Denied" [icon: lock]
```

Run `d6s new matrix example.d6s --view badges` to start with this example.

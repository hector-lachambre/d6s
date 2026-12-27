# Group lanes

Arrange groups in parallel lanes. Each element belongs to one top-level group. Connect elements directly. A manual grid must keep the lanes separate and in declaration order.

Use [the architecture syntax](../kinds/architecture.md). Remove `view: lanes` to see the same data in the default layout.

![Museum collections](../../examples/collections-inventory.svg)

```
architecture "Museum collections" [view: lanes, subtitle: "Current systems and manual exchanges"]

# The lanes view gives each department its own group.
group registration "Registration" {
  service records "Accession register" [icon: file, description: "Local workbook"]
  service images "Photo library" [icon: image]
}
group curation "Curation" {
  service drive "Shared drive" [icon: folder, highlight, description: "No version history"]
  store catalog "Collections DB"
}
group outreach "Outreach" {
  service website "Public catalogue" [icon: globe]
  external partner "Partner museums"
}

# Label the handoffs with the file format or delivery method.
records -> drive "CSV"
images -> drive "JPEG"
drive -> catalog "Manual import"
catalog -> website "Nightly export"
drive -> partner "Email"
```

Run `d6s new architecture example.d6s --view lanes` to start with this example.

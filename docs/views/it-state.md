# Current IT landscape

A view of [architecture](../kinds/architecture.md). Create a source with `d6s new architecture example.d6s --view it-state`.

![Museum collections](../../examples/collections-inventory.svg)

```
architecture "Museum collections" [view: it-state, subtitle: "Current systems and manual exchanges"]

zone registration "Registration" {
  system records "Accession register" [icon: file, description: "Local workbook"]
  system images "Photo library" [icon: image]
}
zone curation "Curation" {
  system drive "Shared drive" [icon: folder, highlight, issue: "No version history"]
  store catalog "Collections DB"
}
zone outreach "Outreach" {
  system website "Public catalogue" [icon: globe]
  external partner "Partner museums"
}

records -> drive "CSV"
images -> drive "JPEG"
drive -> catalog "Manual import"
catalog -> website "Nightly export"
drive -> partner "Email"
```

A zone groups systems by department or phase. Use `issue` to identify a known problem with a system.
Describe each exchange on the arrow. A store represents persistent data. An external system belongs to another organisation.

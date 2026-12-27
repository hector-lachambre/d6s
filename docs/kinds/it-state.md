# Current IT landscape

![Museum collections](../../examples/collections-inventory.svg)

```
it-state "Museum collections" [subtitle: "Current systems and manual exchanges"]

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

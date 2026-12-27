# Numbered steps

A view of [flowchart](../kinds/flowchart.md). Create a source with `d6s new flowchart example.d6s --view steps`.

![Preparing a photo essay](../../examples/photo-essay.svg)

```
flowchart "Preparing a photo essay" [view: steps, subtitle: "From the first brief to publication"]

step brief "Brief" [icon: file, description: "Define the story and its audience"]
step scout "Scout" [icon: location, description: "Choose locations and lighting"]
step shoot "Shoot" [icon: image, description: "Capture portraits and context", highlight]
step edit "Edit" [icon: check, description: "Select a sequence of images"]
step publish "Publish" [icon: globe, description: "Add captions and credits"]
```

Declare three to seven steps in reading order. Numbers follow the source order.
Use an optional built-in icon and a short description for each step. The line shows sequence without implying duration.

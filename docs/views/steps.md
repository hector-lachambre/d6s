# Numbered steps

Follow a single path of steps and events. Long paths wrap into rows, with a return arrow to the first step of the next row. Arrows determine the order, even when the declarations are out of sequence. Labels and dashed links are optional. Use the default layout for groups, branches and cycles.

Use [the flowchart syntax](../kinds/flowchart.md). Remove `view: steps` to see the same data in the default layout.

![Preparing a photo essay](../../examples/photo-essay.svg)

```
flowchart "Preparing a photo essay" [view: steps, subtitle: "From the first brief to publication"]

# Give each step a short label and put the detail in its description.
step brief "Brief" [icon: file, description: "Define the story and its audience"]
step scout "Scout" [icon: location, description: "Choose locations and lighting"]
step shoot "Shoot" [icon: image, description: "Capture portraits and context", highlight]
step edit "Edit" [icon: check, description: "Select a sequence of images"]
step publish "Publish" [icon: globe, description: "Add captions and credits"]

# The steps view numbers the stages along this chain.
brief -> scout -> shoot -> edit -> publish
```

Run `d6s new flowchart example.d6s --view steps` to start with this example.

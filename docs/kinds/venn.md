# Venn diagrams

A `venn` diagram shows what two or three sets have in common, and what belongs to only one of them.

![Community workshop](../../examples/shared-workshop.svg)

```
venn "Community workshop" [subtitle: "Activities by area of interest"]

# Use "only" for an activity unique to one set.
set craft "Woodworking" [only: "Joinery"]
set tech "Electronics" [only: "Radio"]
set art "Design" [only: "Drawing"]

# List the sets that share each activity. The last overlap includes all three.
overlap pair "Robotics" [sets: craft, tech]
overlap design "Furniture" [sets: craft, art]
overlap signals "Lighting" [sets: tech, art]
overlap all "Exhibits" [sets: craft, tech, art, highlight]
```

Use two or three sets. The optional `only` label belongs to the exclusive part of a set.
Name every set involved in an overlap, in any order. Each combination has one region. Use `highlight` to call out one intersection.
Equal circles describe membership. Areas carry no quantitative meaning.

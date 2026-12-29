# Pyramid and funnel diagrams

A `pyramid` diagram shows the levels of a hierarchy, or a funnel with the share that remains at each stage.

## Pyramid

Use `level` for a hierarchy. The first level sits at the top. Each tier is wider
than the one above it. Width shows rank without implying a numerical scale.

![Software tests](../../examples/test-pyramid.svg)

```
pyramid "Software tests"

# List levels from the tip down to the base. The highlight marks the unit tests.
level system "End-to-end tests" [icon: browser]
level integration "Integration tests" [icon: pipeline]
level unit "Unit tests" [icon: code, highlight]
```

Each level accepts an optional icon, description and highlight. For example,
`level unit "Unit tests" [description: "Check one function in isolation"]`
adds a second line. Use `icon: none` to omit an icon.

## Funnel

![Workshop registrations](../../examples/registration-funnel.svg)

```
pyramid "Workshop registrations" [subtitle: "Share of visitors who reached each stage"]

# Give the count still in the funnel at each stage, starting with all visitors.
stage page "Event page" [value: 2400]
stage form "Registration form" [value: 1740]
stage submitted "Submitted" [value: 1260]
stage confirmed "Confirmed" [value: 980]

# Highlight the final attendance count.
stage arrived "Attended" [value: 750, highlight]
```

Use `stage` for a funnel. Each width is proportional to the count and each percentage
uses the first stage as its denominator. Counts must not increase. The first must be positive.
A vertical line marks a positive count narrower than one SVG unit. A zero leaves the row empty.

Use at least two levels or stages. Keep the two forms separate.

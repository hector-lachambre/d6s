# Pyramid and funnel

![Workshop registrations](../../examples/registration-funnel.svg)

```
pyramid "Workshop registrations" [subtitle: "Share of visitors who reached each stage"]

stage page "Event page" [value: 2400]
stage form "Registration form" [value: 1740]
stage submitted "Submitted" [value: 1260]
stage confirmed "Confirmed" [value: 980]
stage arrived "Attended" [value: 750, highlight]
```

Use `stage` for a funnel. Each width is proportional to the count and each percentage
uses the first stage as its denominator. Counts must not increase. The first must be positive.

Use `level` for a hierarchy, listed from the apex down. Its widths encode rank, without a numeric scale.

```
pyramid "Software tests"

level system "End-to-end tests"
level integration "Integration tests"
level unit "Unit tests" [highlight]
```

Use at least two levels or stages. Keep the two forms separate.

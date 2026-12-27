# Polar chart

![Station arrivals](../../examples/station-traffic.svg)

```
polar "Station arrivals" [subtitle: "Mean arrivals per three-hour interval", unit: "trains"]

item midnight "00:00" [value: 6]
item night "03:00" [value: 3]
item dawn "06:00" [value: 22]
item morning "09:00" [value: 43]
item noon "12:00" [value: 32]
item afternoon "15:00" [value: 37]
item evening "18:00" [value: 58, highlight]
item late "21:00" [value: 21]
```

Give four to eight items in clockwise order, starting at twelve o’clock. A spoke starts
at zero in the centre and ends at the item’s value. The outer circle represents the largest
value. Each intermediate circle marks a quarter of that maximum. Use `highlight` for one item.

Very short spokes can disappear at small scales. The numeric labels always give the exact values.

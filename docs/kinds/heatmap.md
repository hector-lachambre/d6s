# Heatmaps

A `heatmap` compares values across two dimensions, such as the visitors of a museum by day and by hour.

![Museum attendance](../../examples/museum-attendance.svg)

```
heatmap "Museum attendance" [subtitle: "Average arrivals per hour", unit: "visitors"]

# Use short column identifiers so each row can refer to an hour by name.
column morning "10:00"
column eleven  "11:00"
column noon    "12:00"
column lunch   "13:00"
column early   "14:00"
column late    "15:00"
column closing "16:00"

# Each row records a day's average visitor count for every time slot.
row wed "Wednesday" [morning: 42, eleven: 75, noon: 56, lunch: 32, early: 65, late: 82, closing: 47]
row thu "Thursday"  [morning: 26, eleven: 52, noon: 48, lunch: 21, early: 46, late: 67, closing: 32]
row fri "Friday"    [morning: 37, eleven: 46, noon: 57, lunch: 36, early: 76, late: 91, closing: 62]
row sat "Saturday"  [morning: 81, eleven: 128, noon: 95, lunch: 74, early: 137, late: 156, closing: 103]
row sun "Sunday"    [morning: 65, eleven: 102, noon: 82, lunch: 47, early: 106, late: 118, closing: 89]
```

Declare the columns in reading order. Give every row one non-negative quantity per column.
The cells share one scale from zero to the largest value. The numbers remain readable without colour.
A missing value is an error. Write zero only for an observed zero.

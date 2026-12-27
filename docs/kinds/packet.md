# Packet structure

![Telemetry frame header](../../examples/frame-header.svg)

```
packet "Telemetry frame header" [row: 32, subtitle: "Illustrative 96-bit format"]

field version  [bits: 4]
field flags    [bits: 4]
field channel  [bits: 8]
field length   "Payload length" [bits: 16, highlight]
field sequence "Sequence number" [bits: 16]
field device   "Device ID" [bits: 16]
field timestamp [bits: 32]
```

The `row` option sets the width in bits, either 8, 16, 32 (the default) or 64. Write each
`field` in order with a positive integer width in `bits`. Only one field can have a `highlight`.

Offsets increase from left to right. The ruler shows boundaries within a row, including its exclusive
end. The number on the left gives the absolute offset of the row. Each field shows its inclusive range
and width in bits. Narrow fields are listed below the drawing. Their starting offsets appear
in the drawing when they fit.

Fill every row exactly. Declare reserved bits as a field and split fields explicitly at row boundaries.
Bit positions alone do not specify byte order.

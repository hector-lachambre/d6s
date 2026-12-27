# Medallion architecture

A view of [layers](../kinds/layers.md). Create a source with `d6s new layers example.d6s --view medallion`.

![Station usage surveys](../../examples/survey-quality.svg)

```
layers "Station usage surveys" [view: medallion, subtitle: "One survey through three data quality tiers"]

tier bronze "Bronze" [storage: "survey-raw", tool: "Collector", format: "JSON", writer: "Field team", example: "Original response"]
tier silver "Silver" [storage: "survey-clean", tool: "Validation job", format: "Parquet", writer: "Data engineers", example: "Validated station code"]
tier gold "Gold" [storage: "survey-marts", tool: "SQL model", format: "Iceberg", writer: "Analysts", example: "Trips per station", highlight]
```

Declare three to six tiers from source to published data. Name the storage location, tool, format, writer and a representative example.
The arrows follow the same dataset through its successive levels of refinement.

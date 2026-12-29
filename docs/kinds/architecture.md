# Architecture diagrams

An `architecture` diagram shows the services, stores and queues of a system, what they send to each other and the groups they belong to.

| Kind | Elements | Composition |
|---|---|---|
| `architecture` | `service`, `store`, `queue`, `person`, `external` | Groups as bands, wide elements above what they lead to, a `store` or a `queue` only when it saves several turns |

![Order processing](../../examples/order-processing.svg)

```
architecture "Order processing" [legend-dashed: "Asynchronous"]

person web "Web shop" [description: "Next.js"]

# The group encloses the platform's own services and data stores.
group platform "Commerce platform" {
  service gateway "API gateway" [description: "TLS, rate limits", icon: gateway]
  service order "Order service" [highlight, description: "validates and prices"]
  store orders [description: "PostgreSQL"]
  queue events "Order events" [description: "Kafka topic"]
  service billing [description: "invoices and refunds"]
  service shipping [description: "labels and tracking"]
}

# Payment and shipping providers sit outside that boundary.
external stripe [description: "card payments"]
external carrier "Carrier API"

# Solid arrows trace the request through to the database write.
web      ->  gateway           "HTTPS"
gateway  ->  order             "POST /orders"
order    ->  orders            "writes"

# Dashed arrows deliver the order event to both consumers.
order    ..> events            "order.created"
events   ..> billing, shipping
billing  ->  stripe            "charge"
shipping ->  carrier           "book pickup"
```

## Views

- [`view: lanes`](../views/lanes.md) for group lanes.
- [`view: integration`](../views/integration.md) for integration.

## Display width

The automatic layout keeps short chains on one row when they fit. Use `[target-width: 800]` to provide the
available width in CSS pixels. The compiler favours layouts that keep standard link labels at 12 px or larger.
This is a preference. It does not resize the SVG or override an explicit grid. Changing the width invalidates
the saved composition. Omit this option when using a named view.

# Database schema diagrams

A `db-schema` diagram shows the tables of a database, their columns and types, and the foreign keys between them.

![Bookstore schema](../../examples/bookstore-schema.svg)

```
db-schema "Bookstore schema" [subtitle: "Orders, line items and catalogue references"]

# Give each column a distinct identifier even when several share the label "id".
table customer "shop.customer" {
  column customer-id "id" [type: "uuid", key]
  column email "email" [type: "text", unique]
  column joined "created_at" [type: "timestamp"]
}

# The index uses column identifiers in lookup order.
table orders "shop.orders" {
  column order-id "id" [type: "uuid", key]
  column buyer "customer_id" [type: "uuid", ref: customer-id]
  column placed "placed_at" [type: "timestamp"]
  index recent "recent_orders" [columns: buyer, placed]
}

table book "shop.book" {
  column book-id "id" [type: "uuid", key]
  column isbn "isbn" [type: "char(13)", unique]
  column name "title" [type: "text"]
  column edition "edition" [type: "integer", null]
}

# Each line links an order to a book. Deleting the order removes its lines.
table line "shop.order_line" {
  column line-id "id" [type: "bigint", key]
  column parent "order_id" [type: "uuid", ref: order-id, cascade]
  column title "book_id" [type: "uuid", ref: book-id]
  column amount "quantity" [type: "integer"]
}
```

Give each column a unique identifier and use a quoted name for the physical SQL column.
A `ref` points to a single primary or unique column with the same declared type. Columns are required unless marked `null`.
Use `cascade` for deletion cascades. Index columns must belong to the same table. Tables alternate between the left and right columns.
This view documents a physical schema. It does not interpret DDL or composite foreign keys.

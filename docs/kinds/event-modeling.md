# Event modeling diagrams

An `event-modeling` diagram shows how a system works over time: the commands, the events they produce and the views they update.

![Conference booking](../../examples/conference-booking.svg)

```
event-modeling "Conference booking" [subtitle: "How a reservation becomes an admission record"]

# Each command produces an event that updates the corresponding view.
stage reserve "Reservation" [command: "Reserve a seat", event: "Seat reserved", view: "Available seats"]
stage pay "Payment" [command: "Record payment", event: "Payment received", view: "Paid bookings"]
stage issue "Ticketing" [command: "Issue a ticket", event: "Ticket issued", view: "Ticket wallet", highlight]
stage scan "Admission" [command: "Scan the ticket", event: "Ticket scanned", view: "Attendee list"]
```

Each stage contains one command, the event it emits and a read model updated by that event.
Use an imperative for the command and a past-tense fact for the event. Stage order does not encode elapsed time.

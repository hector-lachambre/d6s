# User story maps

A `story-map` arranges user stories under the activities they support, and splits them into releases.

![Library self-service](../../examples/library-releases.svg)

```
story-map "Library self-service" [subtitle: "From finding a title to managing a loan"]

# Declare the releases in delivery order.
release first "Pilot"
release next "Public launch"
release later "Follow-up"

# Group stories by user activity and assign each one to a release.
activity find "Discover" [step: "Find a title"] {
  story search "Search by title" [release: first]
  story author "Filter by author" [release: next]
  story save "Save a search" [release: later]
}
activity reserve "Reserve" [step: "Choose a copy"] {
  story branch "Check availability" [release: first]
  story hold "Place a hold" [release: next, highlight]
  story transfer "Request a transfer" [release: later]
}
activity borrow "Borrow" [step: "Collect the book"] {
  story code "Scan a card" [release: first]
  story slip "Email the receipt" [release: next]
}
activity renew "Manage" [step: "Review loans"] {
  story due "View due dates" [release: first]
  story extend "Renew a loan" [release: next]
  story alert "Set a reminder" [release: later]
}
```

Declare releases in delivery order. Each activity describes one step and contains stories assigned to a named release.
Activities run from left to right. A horizontal rule separates each release from the next. Empty cells mean no planned story.

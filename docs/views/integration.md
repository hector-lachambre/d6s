# Integration

Put services, stores and queues in the middle. Connect them to people or external systems. The arrow direction places each external endpoint on the input or output side. One endpoint can appear on several rows. Use the default layout for explicit groups, isolated elements or links within one side.

Use [the architecture syntax](../kinds/architecture.md). Remove `view: integration` to see the same data in the default layout.

![Digital archive](../../examples/archive-platform.svg)

```
architecture "Digital archive" [view: integration, subtitle: "Source systems, platform interfaces and applications"]

# Source systems supply documents, metadata and events.
external scanner "Scan stations" [icon: image]
external library "Library system" [icon: repo]
external museum "Collections" [icon: home]
external field "Field records" [icon: file]

# These interfaces form the middle column of the integration view.
store files "Object storage" [icon: bucket, description: "Original documents"]
service search "Search index" [icon: search, description: "Catalogue metadata", highlight]
queue stream "Event stream" [description: "Change notifications"]

# Readers, portals and workers consume the data.
external reader "Document reader" [icon: browser]
external portal "Public catalogue" [icon: globe]
external staff "Staff portal" [icon: people]
external jobs "Index workers" [icon: processor]

# Label each exchange with its protocol.
scanner -> files "S3"
library -> search "OAI-PMH"
museum -> search "HTTPS"
field -> stream "MQTT"
files -> reader "HTTPS"
search -> portal "REST"
search -> staff "GraphQL"
stream -> jobs "AMQP"
```

Run `d6s new architecture example.d6s --view integration` to start with this example.

# Platform integration

A view of [architecture](../kinds/architecture.md). Create a source with `d6s new architecture example.d6s --view integration`.

![Digital archive](../../examples/archive-platform.svg)

```
architecture "Digital archive" [view: integration, subtitle: "Source systems, platform interfaces and applications"]

source scanner "Scan stations"
source library "Library system"
source museum "Collections"
source field "Field records"

interface files "Object storage" [description: "Original documents"]
interface search "Search index" [description: "Catalogue metadata", highlight]
interface stream "Event stream" [description: "Change notifications"]

consumer reader "Document reader"
consumer portal "Public catalogue"
consumer staff "Staff portal"
consumer jobs "Index workers"

scanner -> files "S3"
library -> search "OAI-PMH"
museum -> search "HTTPS"
field -> stream "MQTT"
files -> reader "HTTPS"
search -> portal "REST"
search -> staff "GraphQL"
stream -> jobs "AMQP"
```

Declare each platform interface with its sources and consumers. Link sources to interfaces, and interfaces to consumers.
Every connection names its protocol. When one endpoint uses several interfaces, it appears once beside each interface.
This view shows boundary connections, excluding internal processing.

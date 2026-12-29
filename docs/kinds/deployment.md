# Deployment diagrams

A `deployment` diagram shows where each part of a system runs: networks, machines, replicas and the external systems they reach.

![Forecast service](../../examples/forecast-infrastructure.svg)

```
deployment "Forecast service" [subtitle: "Production network and replica counts"]

external client "Public website"
external feed "Weather stations"

# Group instances by network boundary and set the replica count on each service.
environment edge "Public subnet" {
  instance proxy "Load balancer" [icon: gateway, replicas: 2]
}
environment private "Application subnet" {
  instance api "Forecast API" [replicas: 3, highlight]
  instance workers "Import worker" [replicas: 2, icon: processor]
}
environment managed "Managed services" {
  store database "Observations"
  queue jobs "Update queue"
}

# Website requests enter through the load balancer.
client -> proxy "HTTPS"
proxy -> api "HTTP"
api -> database "SQL"

# Weather stations send observations through a queue to the import workers.
feed -> jobs "MQTT"
jobs -> workers "AMQP"
workers -> database "SQL"
```

Group runtime instances, stores and queues inside environments. External clients belong outside.
Each instance can declare a positive number of replicas. The count appears alongside the instance name.
Label network connections with the protocol or port they use.

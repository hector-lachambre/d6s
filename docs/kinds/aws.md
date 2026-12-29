# AWS diagrams

An `aws` diagram draws an AWS architecture with the official icons of the services and the official frames of the groups.
Each service has its name under its icon. The groups are `cloud`, `account`, `region`, `zone`, `vpc`, `public-subnet`,
`private-subnet`, `security-group`, `auto-scaling-group`, `instance`, `data-center`, `server`, plus `group` for anything else.

| Kind | Elements | Composition |
|---|---|---|
| `aws` | `service`, `person`, `external` | The conventions of the AWS architecture diagrams |

![Three-tier web application](../../examples/three-tier-web-application.svg)

The source is in [three-tier-web-application.d6s](../../examples/three-tier-web-application.d6s). A smaller one:

```
aws "Orders API"

person client [icon: aws/mobile-client]

region paris "Region eu-west-3" {
  service api "API Gateway" [icon: aws/api-gateway]
  service orders "DynamoDB" [icon: aws/dynamodb]
}

client -> api     "HTTPS"
api    -> orders
```

## Reading the links

Links that reach the same element with the same text and the same style share a line where they run together, and the text is
written once when that line is long enough for it:

```
daily  -> bucket "writes"
weekly -> bucket "writes"
audit  -> bucket "reads"    # another operation: a line of its own
```

The same goes for the links that leave one element. Give an operation the same wording everywhere, and the drawing gets lighter.

The compiler closes the drawing up once it is composed, so an imposed `grid` sets the order of the rows and the columns, not the
distances. For a large architecture, try without a `grid` first: the compiler also compares the ways the links can take.

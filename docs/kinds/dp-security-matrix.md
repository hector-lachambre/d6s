# Access matrix

![Research data access](../../examples/research-access.svg)

```
dp-security-matrix "Research data access" [subtitle: "Effective permissions by team"]

role admin "Administrators"
role curator "Curators"
role analyst "Analysts"
role guest "Visitors"

component originals "Original files"
component clean "Prepared data"
component catalog "Catalogue"
component lab "Notebooks"
component public "Public extracts"

admin -> originals, clean, catalog, lab, public "full"
curator -> originals "read"
curator -> clean, catalog, lab, public "write"
analyst -> clean, catalog, public "read"
analyst -> lab "write"
guest -> public "read"
```

Declare roles and components, then link each role to the components it can access.
Use the labels "full", "write" (read and write), "read" or "none". An omitted assignment means no access.
Each pair can have only one effective permission. The matrix documents access as supplied and does not resolve inherited permissions.

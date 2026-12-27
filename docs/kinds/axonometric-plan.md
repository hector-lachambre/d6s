# Axonometric plan

![Library campus](../../examples/library-campus.svg)

```
axonometric-plan "Library campus" [subtitle: "Buildings by block and number of floors"]

block north {
  building archives "Archives" [floors: 4]
  building gallery "Gallery" [floors: 2]
  building offices "Offices" [floors: 3]
}
block central {
  building lab "Media lab" [floors: 2]
  square court "Courtyard"
  building hall "Library" [floors: 4, highlight]
}
block south {
  building cafe "Café" [floors: 1]
  building theatre "Theatre" [floors: 2]
  square park "Garden"
}
```

Each block adds a row of equal plots. Buildings and open squares follow declaration order on a 2:1 dimetric grid.
Give each building one to eight floors. A horizontal rule separates storeys. Blocks run from the back to the front left.
The plan shows relative positions and storeys, without a physical scale.

# Language

The d6s language describes a diagram in plain text: its type, its elements, their groups and the links between them.

A source starts with the kind of the diagram and its title. Every line that follows is a statement, and all of them have the same
form:

```
type name "Title" [options] { what it holds }
```

```
architecture "Order processing" [subtitle: "From the shop to the carrier", legend-dashed: "Asynchronous"]

person web "Web shop" [description: "Next.js"]

group platform "Commerce platform" {
  service api "Order API" [highlight, description: "validates and prices"]
  store orders [description: "PostgreSQL"]
  queue events
}

web -> api     "POST /orders"
api -> orders  "writes"
api ..> events
```

- **Name:** what the links refer to, in lower case, with hyphens between words. It can be used before it is declared.
- **Text:** what the drawing shows. Without it, `order-events` reads `Order events` and `api-key` reads `API key`.
- **Options:** between brackets, in any order, separated by commas or by new lines. Some stand alone (`highlight`), the others have
  a value (`icon: browser`, `description: "…"`).
- **Braces:** what the statement holds, for a group, a table, a section, an element of a tree or an idea. A short block fits on
  one line, where the word that opens its first statement also opens the next ones: `{ service api  service worker }`. After a
  `}`, any statement can follow: `{ node b { node c }  node d }`.

| Statement | Meaning |
|---|---|
| `service api "Order API"` | An element. Its type comes from the [kind](../README.md#kinds-of-diagrams) of the diagram |
| `group shop "Commerce platform" { … }` | A frame around elements, can be nested |
| `a -> b "Label"` | A link. `..>` is dashed, `<->` and `<..>` go both ways |
| `a, b -> c, d` | One link from each source to each target |
| `a -> b -> c` | A chain, the same as `a -> b` and `b -> c`. The links that have a label are written one by one |
| `grid { … }` | An imposed composition, see below |

| Option of an element | Meaning |
|---|---|
| `description: "…"` | A second line, smaller |
| `icon: browser` | An [icon](#icons), or the path of an SVG file between quotes. `none` removes the usual one |
| `highlight` | The one element the reader should see first |

| Option of the diagram, on its first line | Meaning |
|---|---|
| `subtitle: "…"` | A line under the title |
| `language: fr` | The language of the words that the drawing adds: dates, headers and legends. `en` by default |
| `theme: dark`, `theme: "path.toml"` | The colours, `light` by default |
| `coloured` | Use the theme’s colours for [mind map branches](kinds/mindmap.md) and [Sankey flows](kinds/sankey.md) |
| `links: curved` | Curves instead of right angles |
| `direction: down`, `direction: right` | The way a [tree](kinds/tree.md) is read, chosen by the compiler without it |
| `legend-dashed: "…"`, `legend-highlight: "…"` | What the dashed links or the highlight mean |
| `start: 2027-03-01` | The first day of a [Gantt chart](kinds/gantt.md) |
| `unit: "k€"` | The unit of the quantities, in [Sankey diagrams](kinds/sankey.md), [bar charts](kinds/bar.md), [donut charts](kinds/donut.md), [treemaps](kinds/treemap.md), [line charts](kinds/line.md) and [heatmaps](kinds/heatmap.md) |
| `numbered` | A number on each step, link or layer, see [Numbers](#numbers) |
| `delta` | Two versions in one drawing, see [Two versions](versions.md) |

The compiler refuses an option that a statement does not have, and tells which ones it has.

## Interactive SVG

Use `d6s build diagram.d6s --interactive` to write `diagram.interactive.svg` alongside the usual SVG.
The option also works with `watch` and `diff`. It uses the same composition and theme as the static exports.

The supported layouts are `architecture` (including `view: lanes`), `aws`, `deployment`, `flowchart`,
`swimlane`, `states`, `classes`, `entities` and `dependency`. Other views keep their static layout.
The playground enables **Interactive preview** by default for supported layouts. Toggle it off for a static preview.
The playground keeps your choice when you switch examples until you reload the page.
**Export > SVG** always saves a static file. Choose **Export > Interactive SVG** to keep the interactions.

```
architecture "Queue monitoring"

service monitor "Monitor" [tooltip: "Polls the number of pending messages."]
queue jobs "Jobs" [href: "https://www.rabbitmq.com/docs/queues"]
monitor -> jobs "Inspect"
```

Hover or tab to an element to see its immediate neighbours. An arrow and its label select the same connection.
Click or press Enter to pin the selection. Click the background or use **Clear selection** in the bottom right corner to reset it.
The browser's Back button restores the previous selection. In the interactive preview, zoom in and scroll to inspect
a larger diagram. **Fit diagram** restores the full view without clearing the selection.

`tooltip` supplies the text of the native SVG tooltip. It defaults to the description, if present.
`href` adds a separate arrow button that opens an absolute HTTP or HTTPS URL in a new tab.
Neither option changes the static drawing.

Open the SVG directly in a browser with CSS `:has()` support, or embed it as a document using an `object`
or `iframe`. An `img` displays a static image. The SVG contains no JavaScript.

## Comments

Use `#` to explain a group of statements or a choice that affects the drawing. Comments stay in the source. Inside a quoted label, `#` is ordinary text.

```
architecture "Image processing"

# Both services write to the same store.
service upload
service resize
store images
upload, resize -> images
```

In [class diagrams](kinds/classes.md), `# origin: Point` inside a class declares a protected field. Place comments above the class to avoid ambiguity.

## Icons

`icon: browser` takes an icon of the built-in line set, `icon: aws/lambda` one of the 765 icons of AWS, in every kind of diagram.
`d6s icons` lists the first ones, and `d6s icons aws gateway` searches the second ones.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="images/dark/icons.svg">
  <img src="images/icons.svg" alt="The 50 built-in icons with their names, by theme" width="720">
</picture>

The AWS icons come from the [official package](https://aws.amazon.com/architecture/icons/) of July 2026, converted by
[assets/aws/import.py](../assets/aws/import.py). Their drawing is never changed: a dark background gets the version that AWS made
for it. They stay the property of AWS and are not covered by the licence of the code, see [Licence](../README.md#licence).

For the logo of a product, give the path of an SVG file between quotes, from the folder of the source:

```
service proxy "nginx" [icon: "logos/nginx.svg"]
```

The file is copied into the drawing, which stays a single file, and keeps its colours in every theme. A square one fills the place
of the icon, any other is centred in it. d6s ships no product logo: take them from their owner or from a set such as
[Simple Icons](https://simpleicons.org), and follow the terms of the brand. The playground of the website reads no file.

## Grid

Without a `grid`, the compiler composes. With one, the author decides which cell each element sits in, as with
`grid-template-areas` in CSS. `.` is an empty cell, and a repeated name stretches the element.

```
grid {
  web  api  orders
  .    api  events
}
```

`d6s grid` prints the composition the compiler chose, which is the easiest starting point.

## Numbers

With `numbered` on its first line, a diagram has numbers that a page can refer to: "at step 3, …".

![Uploading a photo](../examples/photo-upload.svg)

- **`flowchart` and `swimlane`:** the steps are numbered, in the order the links of the source name them. The order of the links is
  therefore the order of the process, whatever the lane each step is declared in. Decisions, events and stores have no number.
- **`architecture`, `aws` and `sequence`:** the links are numbered, in the order of the source. The first ones to reach an element
  follow the reading direction.
- **`layers`:** the layers are numbered from the lowest one, as those of the OSI model.

In a [`delta`](versions.md), what is removed has no number, so the numbers are those of the new version. The other kinds have
no such option.

## Themes

A theme is a TOML file with the keys of [themes/light.toml](../themes/light.toml). A text colour under a contrast of 4.5:1 is refused.

By default, branches and flows use the theme’s neutral colours. Add `coloured` to the diagram header to
use the optional `palette` array from the theme. Both built-in themes supply six colours. The list repeats
when exhausted. A custom theme with no palette or an empty list keeps the neutral colours.

## Formal grammar

This is the form that every kind shares, in the EBNF of ISO/IEC 14977. The words that open a statement and the options it takes
depend on the kind: [its page](kinds/README.md) lists them.

```ebnf
(* Structure: spaces can stand between two items. *)

source       = { newline } , header , { breaks , statement } ,
               { newline } ;
breaks       = newline , { newline } ;
header       = name , text , [ options ] ;

statement    = declaration | link | row | field | member ;
declaration  = name , [ subject ] , [ text ] , [ options ] ,
               [ block , { else } ] ;
subject      = reference | date , [ ".." , date ] ;
block        = "{" , { newline } ,
               [ statement , { breaks , statement } , { newline } ] ,
               "}" ;
else         = { newline } , "else" , [ text ] , block ;

link         = ends , joint , ends ,
               ( [ number ] , [ text ] | { joint , ends } ) ,
               [ options ] ;
ends         = reference , { "," , reference } ;
joint        = [ multiplicity ] , arrow , [ multiplicity ] ;
arrow        = "->" | "..>" | "<->" | "<..>" | "->>" | "--" ;
multiplicity = count | digits , [ ".." , ( digits | "*" ) ] ;
count        = "1" | "*" | "0..1" | "0..*" | "1..*" ;

options      = "[" , { newline } , option , { separator , option } ,
               [ separator ] , "]" ;
option       = word , [ ":" , value ] ;
value        = text | word , { "." , word } , { "," , word } ;
separator    = "," , { newline } | breaks ;

(* In a grid or a phase. *)
row          = cell , { cell } ;
cell         = reference | "." ;

(* In an entity. *)
field        = word , [ word | text ] , [ options ] ;

(* In a class, an interface or an enumeration. *)
member       = signature , [ options ] | constant ;
signature    = [ sign ] , identifier ,
               [ "(" , [ parameter , { "," , parameter } ] , ")" ] ,
               [ ":" , type ] ;
parameter    = identifier , [ ":" , type ] ;
sign         = "+" | "-" | "−" | "#" | "~" ;

(* Tokens: no space inside, and the longest one is read. *)

(* An identifier in a class diagram, a name elsewhere. *)
reference    = name | identifier ;
name         = lower , { lower | digit } ,
               { "-" , ( lower | digit ) , { lower | digit } } ;
identifier   = letter , { letter | digit | "_" } ;

word         = character , { character } ,
               [ "(" , { ? any character but ")" ? } , ")"
               | "[" , { digit } , "]" ] ;
character    = letter | digit | "_" | "-" | "/" ;
text         = '"' , { plain | '\"' | '\\' } , '"' ;
plain        = ? any character but '"', "\" and a line break ? ;

date         = year , [ "-" , pair , [ "-" , day ] ] | time ;
day          = pair , [ "T" , time ] ;
year         = pair , pair ;
time         = pair , ":" , pair ;
pair         = digit , digit ;
number       = digits , [ "." , digits ] ;
digits       = digit , { digit } ;
digit        = "0" | "1" | "2" | "3" | "4"
             | "5" | "6" | "7" | "8" | "9" ;

lower        = ? a letter from "a" to "z" ? ;
letter       = ? any letter ? ;
type         = ? any text, up to the options, the next parameter
                 or the end of the line ? ;
constant     = ? any text without a space, "(", ":" or "," ? ;
newline      = ? the end of a line ? ;
```

Some rules depend on the context, which EBNF does not express:

- **Block on one line:** a statement also ends before the word that opened the first statement of the block, and after a `}`.
- **Word before an arrow:** a word ends where `->` or `-->` starts, so `a->b` is a link.
- **Comment:** `#` starts one, up to the end of the line, except inside a text and before a [member of a class](#comments).
- **List in an option:** after a comma, a word that is not an option of the statement continues the list:
  `[implements: Drawable, Printable]`.
- **Depth:** a statement can be inside 32 blocks at most.

# Using d6s with LLMs

Give your assistant the diagram type, the facts it should show and a working example. Ask it to write a `.d6s` file and check the result with the compiler.

## Reference files

- [llms.txt](https://hector-lachambre.github.io/d6s/llms.txt) lists the diagram types, views and annotated sources. Use it to find a single example that matches the task.
- [llms-full.txt](https://hector-lachambre.github.io/d6s/llms-full.txt) contains the language guide, CLI commands and all type and view references in one Markdown file. Attach it when the assistant cannot open links.

For a small context window, attach just the relevant `.d6s` example. The [diagram gallery](kinds/README.md) shows the available layouts.

## Prompt

This example describes a photo library. Replace the facts with your own and keep the output requirements.

```prompt
Write a d6s architecture diagram titled "Uploading a photo".
Use the attached d6s reference for syntax.

A mobile app asks the Photo API for an upload address, then
sends the file directly to the Originals object store.
The store sends one message per photo to the Uploads queue.
A thumbnail service consumes the message, writes three sizes
to Originals and updates a PostgreSQL catalogue.

Group the backend inside Photo library. Keep the app outside.
Highlight the API with a gateway icon. Number the links.
Use dashed arrows for both queue links and explain them
in the legend.

Return one complete .d6s source with short section comments.
Keep identifiers stable and use only the components listed above.
If you have the d6s CLI, run d6s check and fix any errors.
```

## Example output

Save the source as [photo-upload.d6s](../examples/photo-upload.d6s). The phone and the thumbnail service both write to the same store.

```
architecture "Uploading a photo" [numbered, legend-dashed: "Asynchronous"]

person phone "Mobile application"

# The client sits outside the platform that handles storage and processing.
group platform "Photo library" {
  service api "Photo API" [highlight, icon: gateway]
  store originals [description: "object storage"]
  queue uploads [description: "one message per photo"]
  service resizer "Thumbnail service" [description: "three sizes"]
  store catalogue [description: "PostgreSQL"]
}

# The phone requests an upload address, then sends the file directly to storage.
phone     ->  api        "request an address"
phone     ->  originals  "send the file"

# The queued event starts thumbnail generation after the upload.
originals ..> uploads    "file received"
uploads   ..> resizer
resizer   ->  originals  "write the thumbnails"
resizer   ->  catalogue  "record"
```

![Uploading a photo](../examples/photo-upload.svg)

## Validation

Run the [CLI](cli.md) in the folder containing `photo-upload.d6s`. The first command checks the source without writing files. The second produces an SVG.

```sh
d6s check photo-upload.d6s
d6s build photo-upload.d6s
```

If a check fails, give the assistant the exact diagnostic and the current source. Ask for the smallest change that fixes the error. After a successful build, review the SVG against the original facts. In this example, the file should travel directly from the phone to Originals. Only the two queue links should be dashed.

## Diagram types and syntax

| What to show | Type | Important distinction |
| --- | --- | --- |
| Services and data stores | [Architecture](kinds/architecture.md) | `..>` draws a dashed link. The legend defines its meaning. |
| Messages in time order | [Sequence](kinds/sequence.md) | `->` starts a call, `..>` returns a reply and `->>` sends an asynchronous message. |
| Decisions and outcomes | [Flowchart](kinds/flowchart.md) | Label the links leaving each decision. |
| Work by role | [Swimlane](kinds/swimlane.md) | Declare steps inside lanes and link them in execution order. |
| Counts through successive stages | [Funnel](kinds/pyramid.md#funnel) | Use `pyramid` with `stage` and non-increasing counts. Use `level` for a hierarchy. |

A [view](views/README.md) changes the layout while preserving the type's syntax. For an existing diagram, keep its identifiers and edit the visible labels. Let d6s reuse the [layout lock](composition.md) when the structure stays the same.

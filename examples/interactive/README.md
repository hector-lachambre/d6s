# Interactive SVG examples

Build all three examples from the repository root.

```sh
cargo run --release -- build --interactive examples/interactive/*.d6s
```

Open the files ending in `.interactive.svg` directly in a browser.

| Example | What to try |
| --- | --- |
| [Photo library](photo-library.interactive.svg) ([source](photo-library.d6s)) | Hover over Photo API. Its three neighbours stay visible. Click it, move away, then click the background. The small arrow on Resize jobs opens the queue documentation. |
| [Documentation build](package-graph.interactive.svg) ([source](package-graph.d6s)) | Tab to Parser in the dark theme. Press Enter to pin its importers and its dependency. Choose **Clear selection** to restore the full graph. |
| [Document review](review.interactive.svg) ([source](review.d6s)) | Hover over the Yes label and then the curved arrow. Both identify the same two steps. Select Ready? to compare the two outcomes. |

The ordinary `.svg` files remain static. Open one alongside its interactive version to compare the layout.

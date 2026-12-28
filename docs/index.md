# Your first diagram

Write a short description of a photo sharing service, then compile it into an SVG and a PNG. d6s chooses where to place each element and how to route the links.

![Photo sharing](../examples/photo-sharing.svg)

[Open the playground](https://hector-lachambre.github.io/d6s/playground/) to try d6s in your browser. Select **Examples** and search for “Photo sharing” to follow along. Press **Ctrl+Space** in the editor for suggestions. Choose **Export** to save the source, SVG or PNG.

The compiler runs locally. **Share** copies a URL containing the entire source, including comments. Anyone with the link can read it.

## Install d6s

[Download the CLI](../README.md#installation) for your operating system and processor. Extract the archive and add the folder containing `d6s` (`d6s.exe` on Windows) to your `PATH`. Open a terminal and check the installation.

```sh
d6s --version
```

If you use VS Code, the [extension](../README.md#vs-code) includes the compiler. Download the VSIX for your system and run **Extensions: Install from VSIX...** in the command palette. You can follow the example in the editor without installing the CLI separately.

## Write the source

Save this example as [photo-sharing.d6s](../examples/photo-sharing.d6s). The first line selects the [architecture diagram](kinds/architecture.md) and sets its title.

```
architecture "Photo sharing"

# Declare the visitor, the application and its two data stores.
person visitor
service app "Web application"
store accounts [description: "PostgreSQL"]
store photos [description: "object storage"]

# Links use identifiers, so you can change labels without rewriting links.
visitor -> app "HTTPS"
app -> accounts "signs in"
app -> photos "uploads"
```

The links use identifiers such as `app`. Changing the label `"Web application"` leaves the links intact. Try adding `highlight` to the service.

```
service app "Photo API" [highlight, icon: gateway]
```

## Build and preview

Run these commands from the folder where you saved the file. The first checks the source. The second writes `photo-sharing.svg` and `photo-sharing.png` alongside it.

```sh
d6s check photo-sharing.d6s
d6s build photo-sharing.d6s --png
```

In VS Code, open the source and run **d6s: Open Preview to the Side**. Run **d6s: Build SVG and PNG** to save both images.

## Update the diagram

Use `watch` to rebuild the SVG on each save. Stop the process with `Ctrl+C`.

```sh
d6s watch photo-sharing.d6s
```

Commit `photo-sharing.d6s.lock` with the source to keep the [layout](composition.md) stable when labels change. To try a different example, choose a [diagram type](kinds/README.md) or generate a starter file with the [command line](cli.md).

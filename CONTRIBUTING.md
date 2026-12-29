# Contributing

```sh
cargo nextest run --release   # unit tests, language, reference drawings, large diagrams, hundreds of random sources
cargo run -- build examples/*.d6s   # after a deliberate change of the drawing
```

The dark drawings of the README are made from the examples of the same name:

```sh
cargo run -- build examples/order-processing.d6s --theme dark --out docs/images/dark
```

Each kind is a module of [src/kinds/](src/kinds/mod.rs): its language (`Grammar`) and what the engine can do for it (`Traits`).
What only this kind has goes in a type of its own, which the parser stores in `Diagram::content` and the renderer reads with `get`.
The rest of the compiler reads both and never asks which kind it draws, which a test checks. To add a kind, write its module,
add it to `ALL`, and give it a page in [docs/kinds/](docs/kinds), with a drawing and a source to copy, a row in the table of the
[README](README.md#kinds-of-diagrams) and its drawing among [the others](docs/kinds/README.md).

The tests compose hundreds of diagrams, so run them in release with [nextest](https://nexte.st), as the workflow does: a debug build
takes over ten minutes. The version of Rust is in [rust-toolchain.toml](rust-toolchain.toml).

Every push to `main` that adds a feature, fixes a bug or breaks something makes a release: once the tests pass, the
[workflow](.github/workflows/ci.yml) reads the [Conventional Commits](https://www.conventionalcommits.org), sets the version, writes
[CHANGELOG.md](CHANGELOG.md) and publishes the binaries. A `docs`, `refactor` or `chore` commit waits for the next one.
The site is published after the same tests, on every push.

The VS Code extension is a thin client: what it says about a source comes from [src/language/editor.rs](src/language/editor.rs), which reads the
same grammars, so a new kind has its completions without a change there. `editors/vscode/package.sh linux-x64 target/release/d6s`
packages it.

A built-in icon is a file of [assets/icons/](assets/icons): one stroke of 1.75 on a grid of 24, without a colour. Add its name to
[src/drawing/icons.rs](src/drawing/icons.rs) and to [docs/images/icons.d6s](docs/images/icons.d6s), then build this sheet in both themes.

The logo is in [assets/brand/](assets/brand). `editors/vscode/icon.png` is its `icon.svg` at 256 pixels, and `editors/vscode/file.svg`
the same mark drawn for 16 pixels, with a wider gap at the crossing.
`social-preview.png` is uploaded by hand in the settings of the GitHub repository.

The visual direction and its reference drawings are in [design/](design/tokens.md). Where they differ, the code is right.

## Website

The Next.js App Router generates the homepage, playground and documentation as a static site.
Use Node.js 24 or later (the workflow has 26) and the Rust toolchain from the repository root.

```sh
cargo install wasm-bindgen-cli --locked --version "$(sed -n 's/^wasm-bindgen = "=\(.*\)"$/\1/p' Cargo.toml)"
npm ci --prefix site --ignore-scripts
npm run dev --prefix site
```

Open [the local site](http://localhost:3000). Edit the Markdown guides in [docs](docs)
and the examples in [the catalogue](site/src/catalog.ts). Restart the development server
after changing examples, the worker or the Rust compiler. The preparation step builds the
WebAssembly compiler and its TypeScript declarations, then compiles the worker and the dark previews.
The app and worker share a [message protocol](site/worker/protocol.d.ts). Run
`npm run typecheck --prefix site` to check both with their respective browser APIs.
Keep the CLI version of wasm-bindgen in sync with the Rust dependency and both CI workflows.

To test a production build at the root of a local HTTP server, run

```sh
npm run build --prefix site
npm run typecheck --prefix site
npm test --prefix site
npm run test:browser --prefix site  # requires Google Chrome
python3 -m http.server 3000 --bind 127.0.0.1 --directory site/out
```

The site is served at the root of [d6s.lantia.dev](https://d6s.lantia.dev/), the custom domain of GitHub Pages. To serve it
under a path, set `NEXT_PUBLIC_BASE_PATH` for both the build and the tests. The workflow publishes the entire `site/out` directory, including the route
payloads and the `_next` assets. Local links use `next/link`. Use the `asset` helper
for public files and requests that need the project prefix.

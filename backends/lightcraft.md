# Run LightCraft Through the Rust CLI

Run these commands from the ArtCraft Skills repository root. ArtCraft passes arguments to `lightcraft-cli` and preserves its exit code. It looks for the executable in `PATH` or `~/.local/bin`. Set `LIGHTCRAFT_CLI` if it is installed elsewhere.

Launch LightCraft with `--control 7980` to work with the open library. Confirm the library and photo before editing. If the running instance lacks a control port, check how it was launched before opening another instance. For an isolated test library, use `--memory --no-demo` with a separate or empty configuration directory.

```bash
cargo run --quiet -- lightcraft run --connect ui.inspect '{}'
cargo run --quiet -- lightcraft run --connect catalog.query '{"limit":20}'
cargo run --quiet -- lightcraft run --connect engine.commands '{"filter":"mask."}'
cargo run --quiet -- lightcraft run --connect develop.controls '{"section":"light"}'
```

Each command returns one JSON line with `ok` and either `result` or `error`. Use the actual photo ID from `catalog.query` or the result of `library.import` with `mode: "add"`. Before running commands on the active photo, use `library.select` to select only the target. Read `develop.get` and `history.list` before trying changes.

```bash
cargo run --quiet -- lightcraft run --connect library.select '{"ids":[42],"mode":"replace"}'
cargo run --quiet -- lightcraft run --connect develop.get '{"id":42}'
cargo run --quiet -- lightcraft run --connect app.export \
  '{"path":"/absolute/path/before.jpg","format":"jpeg","colorSpace":"srgb","longEdge":1600,"metadata":"none","background":false}'
```

Export each preview to a new path. Use the same dimensions, crop, and color space when comparing versions. For a single-file export, `app.export` uses the active photo. Check the available parameters for your version before using a new command. To run a series of known commands, `lightcraft run --connect --script <file>` accepts JSON Lines in the form `{"command":"<id>","params":{}}` and stops on error by default.

Mask coordinates and healing points range from `0` to `1`, with the origin at the top left. For a rectangular crop with zero rotation, flips off, and default perspective, map a point `(u, v)` from the cropped preview to `(x0 + u × (x1 − x0), y0 + v × (y1 − y0))` using the bounds in `crop.geometry.rect` from `develop.get`. For other geometry, verify the position with a test point or mask in the preview. To inspect at actual pixel size, use `view.detail` followed by `view.zoom100` in the UI session.

Use `history.restore` with the baseline cursor on the correct photo to revert a trial. If there is no baseline History step, undo the actions from that trial. If you need to preserve History steps after the cursor, work on a virtual copy. Use new output paths for previews, intermediate TIFFs, and delivery files.

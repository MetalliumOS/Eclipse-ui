# Eclipse-ui

The Metro-style GUI toolkit for [Metallium-OS](https://github.com/MetalliumOS/Metallium-kernel): flat colour, large light type, motion instead of chrome, touch first (mouse and keyboard work too).
Built on `metallium-gfx` (drawing) and `metallium-input` (pointer events and gestures). `no_std`, integer maths only, host-tested.

| Module | What it is |
|---|---|
| `theme` | The palette, accent colours, tile unit, gutter and margins |
| `anim` | Easing (`ease_out`, `ease_in_out`) and `Tween`, in fixed point |
| `scroll` | `Scroller`: drag, fling with friction, rubber band at the ends, snapping to pages (the panorama's motion) |
| `tile` | Tile sizes (small, medium, wide, large) and grid packing (`pack` down columns, `pack_rows` across rows) |
| `metrics` | `Metrics::for_screen`: columns, unit, margins and text scale from the screen size (phone upright: four columns; wider: more) |

Other crates: `eclipse-proto` (the window protocol), `eclipse-client` (the program side: connect, make windows, draw, events) and `eclipse-app` (its transport on Metallium-OS system calls). A program with `permission = display` opens a window; the shell shows it as a full-screen page.

Next: pivot pages, lists, app bar, text input, transitions, a typeface in several sizes, dual-screen pages.

```sh
cargo test
```

License: Apache-2.0 OR MIT.

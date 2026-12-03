# eclipse-ui

The Metro-style GUI toolkit for [Metallium-OS](https://github.com/anthonydarkoonx/metallium-os): flat colour, large light type, motion instead of chrome, touch first (mouse and keyboard work too).
Built on `metallium-gfx` (drawing) and `metallium-input` (pointer events and gestures). `no_std`, integer maths only, host-tested.

| Module | What it is |
|---|---|
| `theme` | The palette, accent colours, tile unit, gutter and margins |
| `anim` | Easing (`ease_out`, `ease_in_out`) and `Tween`, in fixed point |
| `scroll` | `Scroller`: drag, fling with friction, rubber band at the ends, snapping to pages (the panorama's motion) |
| `tile` | Tile sizes (small, medium, wide, large) and column-first grid packing |

Next: pivot pages, lists, app bar, text input, transitions, an app model for full-screen pages (dual-screen later).

```sh
cargo test
```

License: Apache-2.0 OR MIT.

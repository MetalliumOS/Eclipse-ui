# Eclipse-ui

[![CI](https://github.com/MetalliumOS/Eclipse-ui/actions/workflows/ci.yml/badge.svg)](https://github.com/MetalliumOS/Eclipse-ui/actions/workflows/ci.yml)

> Part of [Metallium-OS](https://github.com/MetalliumOS). To build the whole system from one clone: `git clone --recursive https://github.com/MetalliumOS/Metallium-OS`.

The Metro-style GUI toolkit for [Metallium-OS](https://github.com/MetalliumOS/Metallium-kernel): flat colour, large light type, motion instead of chrome, touch first (mouse and keyboard work too).
Built on `metallium-gfx` (drawing) and `metallium-input` (pointer events and gestures). `no_std`, integer maths only, host-tested.

| Module | What it is |
|---|---|
| `theme` | The dark and light palettes (and high contrast), accent colours, tile unit, gutter and margins |
| `anim` | Easing (`ease_out`, `ease_in_out`) and `Tween`, in fixed point |
| `scroll` | `Scroller`: drag, fling with friction, rubber band at the ends, snapping to pages (the panorama's motion) |
| `tile` | Tile sizes (small, medium, wide, large) and grid packing (`pack` down columns, `pack_rows` across rows) |
| `fonts` | The typefaces (IBM Plex, smooth and proportional) and which size a screen gets |
| `form` | Pages of setting rows: a label with a switch, a choice, a slider, a stepper, a value or a link |
| `metro` | The Metro look shared by the shell and every program: page heads, lists, tiles |
| `widgets` | The pieces of a page that hold state (text fields and the like): plain logic plus a `draw`, host-tested |
| `osk` | The on-screen keyboard: layout, hit testing and drawing in the theme's colours (shared by the shell and the login screen) |
| `time` | The clock, the date and time zones as people read them |
| `metrics` | `Metrics::for_screen`: columns, unit, margins and text scale from the screen size (phone upright: four columns; wider: more) |

Other crates: `eclipse-proto` (the window protocol), `eclipse-client` (the program side: connect, make windows, draw, events) and `eclipse-app` (its transport on Metallium-OS system calls). A program with `permission = display` opens a window; the shell shows it as a full-screen page.

Next: pivot pages, lists, app bar, text input, transitions, a typeface in several sizes, dual-screen pages.

```sh
cargo test
```

## Licence

Licensed under either of [Apache License, Version 2.0](LICENSE-APACHE) or [MIT license](LICENSE-MIT), at your option.

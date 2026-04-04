# VRX-64-clock-retro

A retro digital clock slide for the [vzglyd](https://github.com/vzglyd/vzglyd) display engine. It recreates the old VRX-64 dashboard clock style with a starfield background, crescent moon, and NES-inspired bitmap text.

## Usage

Build the slide:

```bash
./build.sh
```

This produces `clock-retro.vzglyd`, a packaged slide ready to be placed in your vzglyd slides directory.

## Tracing

This slide uses the traced entrypoint wrapper from `VRX-64-slide`, so `vzglyd_init` and
`vzglyd_update` guest spans appear automatically when tracing is enabled in either host.

Native capture example:

```bash
cargo run --manifest-path /home/rodgerbenham/.openclaw/workspace/VRX-64-native/Cargo.toml -- \
  --trace \
  --scene /home/rodgerbenham/.openclaw/workspace/lume-clock-retro/clock-retro.vzglyd
```

For web profiling, serve the bundle through the canonical `VRX-64-web/web-preview/view.html`
player and use `Start Trace` / `Stop & Download`.

## Requirements

- Rust stable with `wasm32-wasip1` target: `rustup target add wasm32-wasip1`

## License

Licensed under either of [MIT](LICENSE-MIT) or [Apache-2.0](LICENSE-APACHE) at your option.

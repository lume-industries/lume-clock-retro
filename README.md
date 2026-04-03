# VRX-64-clock-retro

A retro digital clock slide for the [vzglyd](https://github.com/vzglyd/vzglyd) display engine. It recreates the old VRX-64 dashboard clock style with a starfield background, crescent moon, and NES-inspired bitmap text.

## Usage

Build the slide:

```bash
./build.sh
```

This produces `clock-retro.vzglyd`, a packaged slide ready to be placed in your vzglyd slides directory.

## Requirements

- Rust stable with `wasm32-wasip1` target: `rustup target add wasm32-wasip1`

## License

Licensed under either of [MIT](LICENSE-MIT) or [Apache-2.0](LICENSE-APACHE) at your option.

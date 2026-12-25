# Fatality Loader

A clone of the famous FATALITY loader from Counter-Strike 2 fully written in Rust.

It only recreates the look and feel of the loader. Nothing gets injected or loaded.

## Screenshots

![Product window](screenshots/products.png)

![Load hovered](screenshots/products_load.png)

![Starting](screenshots/intro.png) ![Loading](screenshots/progress.png)

## Building

Windows only.

```
cargo build --release
```

The exe ends up in `target/release/loader.exe` and asks for admin rights when started.

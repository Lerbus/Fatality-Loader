# Fatality Loader

![Rust](https://img.shields.io/badge/Rust-000000?style=for-the-badge&logo=rust&logoColor=white)

A clone of the famous FATALITY loader from Counter-Strike 2 fully written in Rust.

It only recreates the look and feel of the loader. Nothing gets injected or loaded.

## Screenshots

![Product window](screenshots/products.png)

![Starting](screenshots/intro.png) ![Loading](screenshots/progress.png) ![No products](screenshots/error.png)

## Building

Windows only.

```
cargo build --release
```

The exe ends up in `target/release/loader.exe` and asks for admin rights when started.

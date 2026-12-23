
# Image Viewer

A lightweight image viewer for Linux, built with Rust and GTK4.

## Features

- Minimal and responsive interface
- Image browsing with thumbnail sidebar
- Native file picker
- Zoom, pan, and rotation controls
- Fullscreen mode
- Configurable settings

## Supported Formats

- JPEG (`.jpg`, `.jpeg`)
- PNG (`.png`)
- WebP (`.webp`)
- BMP (`.bmp`)

## Keyboard Shortcuts

| Key | Action |
|---|---|
| `O` | Open image |
| `H` / `Left` | Previous image |
| `L` / `Right` | Next image |
| `J` / `K` | Zoom out / in |
| `0` | Fit to window |
| `1` | Actual size |
| `R` | Rotate clockwise |
| `Shift + R` | Rotate counterclockwise |
| `F` | Toggle fullscreen |
| `Tab` | Toggle sidebar and status bar |
| `S` | Open settings |
| `Esc` | Exit fullscreen |

- Mouse wheel to zoom
- Click and drag to pan

## Requirements

- Linux
- GTK4
- Rust and Cargo

## Build

```bash
git clone https://github.com/krhkayra/image-viewer.git
cd image-viewer
cargo build --release
```

Run:

```bash
cargo run --release
```

Install (if Makefile is available):

```bash
sudo make install
```

## Built With

- [Rust](https://www.rust-lang.org/)
- [GTK4](https://www.gtk.org/)
- [Cairo](https://www.cairographics.org/)
- [image-rs](https://github.com/image-rs/image)
- [Serde](https://serde.rs/) and [TOML](https://toml.io/)

## License

[GPL-3.0-or-later](LICENSE)

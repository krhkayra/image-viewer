# Image Viewer
A lightweight, minimal image viewer for Linux, built with Rust and GTK4.

Image Viewer provides a simple and responsive interface for browsing and viewing images, with essential controls and a built-in thumbnail sidebar.

## Features

- **Lightweight:** Built with Rust and GTK4.
- **Minimal interface:** A clean viewing experience without unnecessary clutter.
- **Image browsing:** Navigate between images in the current directory.
- **Thumbnail sidebar:** Browse images through a visual preview list.
- **Native file picker:** Open images from different directories using the system file chooser.
- **Zoom controls:** Zoom in, zoom out, fit to window, and view at actual size.
- **Image rotation:** Rotate images clockwise or counterclockwise.
- **Panning:** Move around zoomed images using mouse dragging.
- **Fullscreen mode:** View images without window decorations.
- **Configurable settings:** Customize the viewer's behavior and appearance.

## Supported Formats

- JPEG (`.jpg`, `.jpeg`)
- PNG (`.png`)
- WebP (`.webp`)
- BMP (`.bmp`)

## Keyboard Shortcuts

| Key | Action |
|---|---|
| `O` | Open an image |
| `H` / `Left` | Previous image |
| `L` / `Right` | Next image |
| `J` | Zoom out |
| `K` | Zoom in |
| `0` | Fit image to window |
| `1` | View at actual size |
| `R` | Rotate clockwise |
| `Shift + R` | Rotate counterclockwise |
| `F` | Toggle fullscreen |
| `Tab` | Toggle sidebar and status bar |
| `S` | Open settings |
| `Esc` | Exit fullscreen |

Additional controls:
- Use the mouse wheel to zoom.
- Click and drag to pan around an image.

## Requirements

- Linux
- GTK4 development libraries
- Rust toolchain (Cargo)

## Building from Source

Clone the repository:

```bash
git clone https://github.com/krhkayra/image-viewer.git
cd image-viewer
```

Build the project:

```bash
cargo build --release
```

Run the application:

```bash
cargo run --release
```

The compiled binary will be available at:

```text
target/release/image-viewer
```

or
```bash
sudo make install
```

## Technology Stack

- **Rust** — Application logic
- **GTK4** — Graphical user interface
- **Cairo** — Image rendering
- **image-rs** — Image decoding
- **Serde / TOML** — Configuration management

## License

This project is licensed under the **GNU General Public License v3.0 or later (GPL-3.0-or-later)**.

See [LICENSE](LICENSE) for details.

## Contributing

Contributions, bug reports, and suggestions are welcome.

Feel free to open an issue or submit a pull request.

---

**Image Viewer** — Simple image viewing for Linux.


use gtk::cairo::{Format, ImageSurface};

use std::path::Path;

pub struct LoadedImage {
    pub surface: ImageSurface,
    pub width: u32,
    pub height: u32,
}

pub fn load_image(path: &Path) -> Result<LoadedImage, Box<dyn std::error::Error>> {
    let image = image::open(path)?.to_rgba8();

    let (width, height) = image.dimensions();

    let mut pixels = image.into_raw();

    // Convert RGBA into Cairo's native-endian ARGB32 layout.
    for pixel in pixels.chunks_exact_mut(4) {
        let r = pixel[0] as u16;
        let g = pixel[1] as u16;
        let b = pixel[2] as u16;
        let a = pixel[3] as u16;

        let r = ((r * a + 127) / 255) as u8;
        let g = ((g * a + 127) / 255) as u8;
        let b = ((b * a + 127) / 255) as u8;

        #[cfg(target_endian = "little")]
        {
            pixel[0] = b;
            pixel[1] = g;
            pixel[2] = r;
            pixel[3] = a as u8;
        }

        #[cfg(target_endian = "big")]
        {
            pixel[0] = a as u8;
            pixel[1] = r;
            pixel[2] = g;
            pixel[3] = b;
        }
    }

    let stride = width as i32 * 4;

    let surface = ImageSurface::create_for_data(
        pixels,
        Format::ARgb32,
        width as i32,
        height as i32,
        stride,
    )?;

    Ok(LoadedImage {
        surface,
        width,
        height,
    })
}

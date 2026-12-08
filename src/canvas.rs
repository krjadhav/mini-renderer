use image::{Rgb, RgbImage};

/// 24-bit RGB framebuffer with a bottom-left origin (OBJ/GL convention).
pub struct Canvas {
    pub width: u32,
    pub height: u32,
    pixels: RgbImage,
}

impl Canvas {
    pub fn new(width: u32, height: u32, clear: [u8; 3]) -> Self {
        Canvas {
            width,
            height,
            pixels: RgbImage::from_pixel(width, height, Rgb(clear)),
        }
    }

    pub fn set(&mut self, x: i32, y: i32, color: [u8; 3]) {
        if x < 0 || y < 0 || x >= self.width as i32 || y >= self.height as i32 {
            return;
        }
        // y-up framebuffer: flip when addressing the image buffer.
        let row = self.height - 1 - y as u32;
        self.pixels.put_pixel(x as u32, row, Rgb(color));
    }

    pub fn get(&self, x: u32, y: u32) -> [u8; 3] {
        let p = self.pixels.get_pixel(x, self.height - 1 - y);
        [p[0], p[1], p[2]]
    }

    pub fn pixels(&self) -> &RgbImage {
        &self.pixels
    }

    pub fn save(&self, path: &str) -> anyhow::Result<()> {
        self.pixels.save(path)?;
        Ok(())
    }
}

pub fn lerp_color(a: [u8; 3], b: [u8; 3], t: f32) -> [u8; 3] {
    let t = t.clamp(0.0, 1.0);
    let mix = |x: u8, y: u8| (x as f32 * (1.0 - t) + y as f32 * t) as u8;
    [mix(a[0], b[0]), mix(a[1], b[1]), mix(a[2], b[2])]
}

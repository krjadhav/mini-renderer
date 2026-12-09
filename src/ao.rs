use crate::canvas::Canvas;

/// Sample the tallest depth-buffer horizon in each of eight screen directions.
/// Distances are in view units so the sampling radius scales with the frame.
pub fn occlusion(depth: &[f32], width: u32, height: u32, focal_pixels: f32) -> Canvas {
    let mut mask = Canvas::new(width, height, [0; 3]);
    let distance = |z: f32| 0.1 / (1. - z);
    let directions = [
        (1, 0),
        (1, 1),
        (0, 1),
        (-1, 1),
        (-1, 0),
        (-1, -1),
        (0, -1),
        (1, -1),
    ];
    for y in 0..height as i32 {
        for x in 0..width as i32 {
            let z = depth[y as usize * width as usize + x as usize];
            if !z.is_finite() {
                continue;
            }
            let center = distance(z);
            let pixel = center / focal_pixels;
            let radius = (0.15 / pixel).max(1.);
            let mut blocked = 0.;
            for (dx, dy) in directions {
                let step_length = ((dx * dx + dy * dy) as f32).sqrt();
                let mut horizon = 0.0f32;
                for j in 1..=5 {
                    let step = (radius * j as f32 / (5. * step_length)).round().max(1.) as i32;
                    let (u, v) = (x + dx * step, y + dy * step);
                    if u < 0 || v < 0 || u >= width as i32 || v >= height as i32 {
                        break;
                    }
                    let other = depth[v as usize * width as usize + u as usize];
                    if !other.is_finite() {
                        continue;
                    }
                    let rise = center - distance(other);
                    if rise <= 0. || rise > 0.2 {
                        continue;
                    }
                    let run = step as f32 * step_length * pixel;
                    horizon = horizon.max(rise / rise.hypot(run));
                }
                blocked += horizon;
            }
            mask.set(x, y, [(255. * (1. - blocked / 8.)) as u8; 3]);
        }
    }
    mask
}

use crate::canvas::Canvas;
use crate::math::Vec3;

/// Integer Bresenham line with slope handling via transposition.
pub fn line(canvas: &mut Canvas, mut x0: i32, mut y0: i32, mut x1: i32, mut y1: i32, color: [u8; 3]) {
    let mut steep = false;
    if (x1 - x0).abs() < (y1 - y0).abs() {
        std::mem::swap(&mut x0, &mut y0);
        std::mem::swap(&mut x1, &mut y1);
        steep = true;
    }
    if x0 > x1 {
        std::mem::swap(&mut x0, &mut x1);
        std::mem::swap(&mut y0, &mut y1);
    }
    let dx = x1 - x0;
    let dy = (y1 - y0).abs();
    let step = if y1 > y0 { 1 } else { -1 };
    let mut err_acc = 0;
    let mut y = y0;
    for x in x0..=x1 {
        if steep {
            canvas.set(y, x, color);
        } else {
            canvas.set(x, y, color);
        }
        err_acc += dy;
        if err_acc * 2 >= dx {
            y += step;
            err_acc -= dx;
        }
    }
}

/// Barycentric coordinates of point (x, y) w.r.t. triangle abc, computed
/// via edge functions. Returns None for degenerate triangles; coordinates
/// may be negative for points outside the triangle.
pub fn barycentric(ax: f32, ay: f32, bx: f32, by: f32, cx: f32, cy: f32, x: f32, y: f32) -> Option<Vec3> {
    let denom = (by - cy) * (ax - cx) + (cx - bx) * (ay - cy);
    if denom.abs() < 1e-9 {
        return None;
    }
    let w0 = ((by - cy) * (x - cx) + (cx - bx) * (y - cy)) / denom;
    let w1 = ((cy - ay) * (x - cx) + (ax - cx) * (y - cy)) / denom;
    let w2 = 1.0 - w0 - w1;
    Some(Vec3::new(w0, w1, w2))
}

/// Fills a screen-space triangle by scanning its bounding box.
pub fn triangle<F>(canvas: &mut Canvas, pts: [Vec3; 3], mut shade: F)
where
    F: FnMut(Vec3) -> [u8; 3],
{
    let min_x = pts.iter().map(|p| p.x).fold(f32::INFINITY, f32::min).max(0.0) as i32;
    let min_y = pts.iter().map(|p| p.y).fold(f32::INFINITY, f32::min).max(0.0) as i32;
    let max_x = pts
        .iter()
        .map(|p| p.x)
        .fold(f32::NEG_INFINITY, f32::max)
        .min(canvas.width as f32 - 1.0) as i32;
    let max_y = pts
        .iter()
        .map(|p| p.y)
        .fold(f32::NEG_INFINITY, f32::max)
        .min(canvas.height as f32 - 1.0) as i32;

    for y in min_y..=max_y {
        for x in min_x..=max_x {
            if let Some(bc) = barycentric(
                pts[0].x, pts[0].y, pts[1].x, pts[1].y, pts[2].x, pts[2].y,
                x as f32 + 0.5, y as f32 + 0.5,
            ) {
                if bc.x >= 0.0 && bc.y >= 0.0 && bc.z >= 0.0 {
                    canvas.set(x, y, shade(bc));
                }
            }
        }
    }
}

/// Depth-tested triangle fill. `zbuf` is width*height floats, one per pixel,
/// y-up indexed (row 0 = bottom). `shade` may discard a fragment with None.
pub fn triangle_z<F>(
    canvas: &mut Canvas,
    zbuf: &mut [f32],
    pts: [Vec3; 3],
    mut shade: F,
) where
    F: FnMut(Vec3) -> Option<[u8; 3]>,
{
    let min_x = pts.iter().map(|p| p.x).fold(f32::INFINITY, f32::min).max(0.0) as i32;
    let min_y = pts.iter().map(|p| p.y).fold(f32::INFINITY, f32::min).max(0.0) as i32;
    let max_x = pts
        .iter()
        .map(|p| p.x)
        .fold(f32::NEG_INFINITY, f32::max)
        .min(canvas.width as f32 - 1.0) as i32;
    let max_y = pts
        .iter()
        .map(|p| p.y)
        .fold(f32::NEG_INFINITY, f32::max)
        .min(canvas.height as f32 - 1.0) as i32;

    for y in min_y..=max_y {
        for x in min_x..=max_x {
            let Some(bc) = barycentric(
                pts[0].x, pts[0].y, pts[1].x, pts[1].y, pts[2].x, pts[2].y,
                x as f32 + 0.5, y as f32 + 0.5,
            ) else {
                continue;
            };
            if bc.x < 0.0 || bc.y < 0.0 || bc.z < 0.0 {
                continue;
            }
            let z = pts[0].z * bc.x + pts[1].z * bc.y + pts[2].z * bc.z;
            let idx = y as usize * canvas.width as usize + x as usize;
            if z <= zbuf[idx] {
                continue;
            }
            if let Some(color) = shade(bc) {
                zbuf[idx] = z;
                canvas.set(x, y, color);
            }
        }
    }
}

/// Shader-driven triangle fill with perspective-correct interpolation.
/// `w` holds the clip-space w of each vertex (before the perspective divide);
/// `pts` are the post-divide screen-space positions. `frag` receives
/// perspective-corrected barycentric weights.
pub fn triangle_shaded<F>(
    canvas: &mut Canvas,
    zbuf: &mut [f32],
    pts: [Vec3; 3],
    w: [f32; 3],
    mut frag: F,
) where
    F: FnMut(Vec3) -> Option<[u8; 3]>,
{
    // Backface cull on the signed screen-space area.
    let area = (pts[1].x - pts[0].x) * (pts[2].y - pts[0].y)
        - (pts[2].x - pts[0].x) * (pts[1].y - pts[0].y);
    if area <= 0.0 {
        return;
    }
    let min_x = pts.iter().map(|p| p.x).fold(f32::INFINITY, f32::min).max(0.0) as i32;
    let min_y = pts.iter().map(|p| p.y).fold(f32::INFINITY, f32::min).max(0.0) as i32;
    let max_x = pts
        .iter()
        .map(|p| p.x)
        .fold(f32::NEG_INFINITY, f32::max)
        .min(canvas.width as f32 - 1.0) as i32;
    let max_y = pts
        .iter()
        .map(|p| p.y)
        .fold(f32::NEG_INFINITY, f32::max)
        .min(canvas.height as f32 - 1.0) as i32;

    for y in min_y..=max_y {
        for x in min_x..=max_x {
            let Some(bc) = barycentric(
                pts[0].x, pts[0].y, pts[1].x, pts[1].y, pts[2].x, pts[2].y,
                x as f32 + 0.5, y as f32 + 0.5,
            ) else {
                continue;
            };
            if bc.x < 0.0 || bc.y < 0.0 || bc.z < 0.0 {
                continue;
            }
            // Screen-space depth is linear in raw barycentrics.
            let z = pts[0].z * bc.x + pts[1].z * bc.y + pts[2].z * bc.z;
            let idx = y as usize * canvas.width as usize + x as usize;
            if z >= zbuf[idx] {
                continue;
            }
            // Perspective-correct weights: lerp(attr/w) / lerp(1/w).
            let iw = [bc.x / w[0], bc.y / w[1], bc.z / w[2]];
            let s = iw[0] + iw[1] + iw[2];
            let bc_p = Vec3::new(iw[0] / s, iw[1] / s, iw[2] / s);
            if let Some(color) = frag(bc_p) {
                zbuf[idx] = z;
                canvas.set(x, y, color);
            }
        }
    }
}

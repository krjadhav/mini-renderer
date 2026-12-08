use crate::canvas::Canvas;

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

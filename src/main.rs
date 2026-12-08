mod canvas;
mod math;
mod model;
mod raster;

use canvas::Canvas;
use model::Model;

const MODEL_PATH: &str = "models/african_head.obj";

fn usage() -> ! {
    eprintln!("usage: mini_renderer --lesson <1> --out <path.png> [--width W] [--height H]");
    std::process::exit(2);
}

fn main() -> anyhow::Result<()> {
    let mut lesson = 0u32;
    let mut out = String::new();
    let mut width = 800u32;
    let mut height = 800u32;

    let mut args = std::env::args().skip(1);
    while let Some(a) = args.next() {
        match a.as_str() {
            "--lesson" => lesson = args.next().and_then(|v| v.parse().ok()).unwrap_or_else(|| usage()),
            "--out" => out = args.next().unwrap_or_else(|| usage()),
            "--width" => width = args.next().and_then(|v| v.parse().ok()).unwrap_or_else(|| usage()),
            "--height" => height = args.next().and_then(|v| v.parse().ok()).unwrap_or_else(|| usage()),
            _ => usage(),
        }
    }
    if lesson == 0 || out.is_empty() {
        usage();
    }

    match lesson {
        1 => lesson1_wireframe(width, height, &out)?,
        _ => anyhow::bail!("unknown lesson {lesson}"),
    }
    println!("wrote {out}");
    Ok(())
}

/// Lesson 1: Bresenham wireframe of the model.
fn lesson1_wireframe(width: u32, height: u32, out: &str) -> anyhow::Result<()> {
    let model = Model::load(MODEL_PATH)?;
    let mut canvas = Canvas::new(width, height, [0, 0, 0]);
    for f in 0..model.faces.len() {
        let tri = model.tri(f);
        for i in 0..3 {
            let a = tri[i];
            let b = tri[(i + 1) % 3];
            let p0x = ((a.x + 1.0) * (width as f32 - 1.0) / 2.0) as i32;
            let p0y = ((a.y + 1.0) * (height as f32 - 1.0) / 2.0) as i32;
            let p1x = ((b.x + 1.0) * (width as f32 - 1.0) / 2.0) as i32;
            let p1y = ((b.y + 1.0) * (height as f32 - 1.0) / 2.0) as i32;
            raster::line(&mut canvas, p0x, p0y, p1x, p1y, [255, 255, 255]);
        }
    }
    canvas.save(out)
}

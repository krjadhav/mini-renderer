mod ao;
mod shadow;
mod scene;
mod canvas;
mod math;
mod model;
mod raster;
mod shader;

use canvas::Canvas;
use model::Model;

const MODEL_PATH: &str = "models/african_head.obj";

fn usage() -> ! {
    eprintln!("usage: mini_renderer --lesson <1> --out <path.png> [--width W] [--height H]");
    std::process::exit(2);
}

fn main() -> anyhow::Result<()> {
    let mut lesson = String::new();
    let mut out = String::new();
    let mut width = 800u32;
    let mut height = 800u32;

    let mut args = std::env::args().skip(1);
    while let Some(a) = args.next() {
        match a.as_str() {
            "--lesson" => lesson = args.next().unwrap_or_else(|| usage()),
            "--out" => out = args.next().unwrap_or_else(|| usage()),
            "--width" => width = args.next().and_then(|v| v.parse().ok()).unwrap_or_else(|| usage()),
            "--height" => height = args.next().and_then(|v| v.parse().ok()).unwrap_or_else(|| usage()),
            _ => usage(),
        }
    }
    if lesson.is_empty() || width == 0 || height == 0 || out.is_empty() {
        usage();
    }

    match lesson.as_str() {
        "1" => lesson1_wireframe(width, height, &out)?,
        "2" => lesson2_triangles(width, height, &out)?,
        "3" => lesson3_zbuffer(width, height, &out)?,
        "4" => lesson4_perspective(width, height, &out)?,
        "5" => lesson5_gouraud(width, height, &out)?,
        "6" | "6a" => scene::Scene::load()?.render(width,height,scene::Pass::Diffuse).save(&out)?,
        "6b" => scene::Scene::load()?.render(width,height,scene::Pass::Normal).save(&out)?,
        "7" => scene::Scene::load()?.render(width,height,scene::Pass::Shadow).save(&out)?,
        "7-depth" => scene::Scene::load()?.render(width,height,scene::Pass::ShadowDepth).save(&out)?,
        "8" => scene::Scene::load()?.render(width,height,scene::Pass::Occlusion).save(&out)?,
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

/// Deterministic per-face pseudo-random color (no rand dependency).
fn face_color(face: usize) -> [u8; 3] {
    let mut h = (face as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15).wrapping_add(0x243F_6A88);
    let mut next = || {
        h ^= h >> 33;
        h = h.wrapping_mul(0xFF51_AFD7_ED55_8CCD);
        h ^= h >> 33;
        (h & 0xFF) as u8
    };
    [next(), next(), next()]
}

/// Lesson 2: filled triangles, flat random colors, backface culling.
fn lesson2_triangles(width: u32, height: u32, out: &str) -> anyhow::Result<()> {
    use math::Vec3;
    let model = Model::load(MODEL_PATH)?;
    let mut canvas = Canvas::new(width, height, [0, 0, 0]);
    for f in 0..model.faces.len() {
        let tri = model.tri(f);
        let to_screen = |v: Vec3| {
            Vec3::new(
                (v.x + 1.0) * (width as f32 - 1.0) / 2.0,
                (v.y + 1.0) * (height as f32 - 1.0) / 2.0,
                v.z,
            )
        };
        let pts = [to_screen(tri[0]), to_screen(tri[1]), to_screen(tri[2])];
        let normal = (tri[2] - tri[0]).cross(tri[1] - tri[0]).normalized();
        if normal.z <= 0.0 {
            continue; // backface
        }
        let color = face_color(f);
        raster::triangle(&mut canvas, pts, |_| color);
    }
    canvas.save(out)
}

/// Lesson 3: z-buffer + diffuse lighting.
fn lesson3_zbuffer(width: u32, height: u32, out: &str) -> anyhow::Result<()> {
    use math::Vec3;
    let model = Model::load(MODEL_PATH)?;
    let mut canvas = Canvas::new(width, height, [0, 0, 0]);
    let mut zbuf = vec![f32::NEG_INFINITY; (width * height) as usize];
    let light_dir = Vec3::new(0.0, 0.0, -1.0);
    for f in 0..model.faces.len() {
        let tri = model.tri(f);
        let normal = (tri[2] - tri[0]).cross(tri[1] - tri[0]).normalized();
        let intensity = -normal.dot(light_dir);
        if intensity <= 0.0 {
            continue;
        }
        let to_screen = |v: Vec3| {
            Vec3::new(
                (v.x + 1.0) * (width as f32 - 1.0) / 2.0,
                (v.y + 1.0) * (height as f32 - 1.0) / 2.0,
                v.z,
            )
        };
        let pts = [to_screen(tri[0]), to_screen(tri[1]), to_screen(tri[2])];
        let c = (255.0 * intensity) as u8;
        raster::triangle_z(&mut canvas, &mut zbuf, pts, |_| Some([c, c, c]));
    }
    canvas.save(out)
}

/// Lesson 4: perspective projection with look-at / projection / viewport matrices.
fn lesson4_perspective(width: u32, height: u32, out: &str) -> anyhow::Result<()> {
    use math::{Mat4, Vec3};
    let model = Model::load(MODEL_PATH)?;
    let mut canvas = Canvas::new(width, height, [0, 0, 0]);
    let mut zbuf = vec![f32::NEG_INFINITY; (width * height) as usize];

    let eye = Vec3::new(1.0, 1.0, 3.0);
    let center = Vec3::new(0.0, 0.0, 0.0);
    let up = Vec3::new(0.0, 1.0, 0.0);
    let light_dir = (eye - center).normalized();

    let view = Mat4::look_at(eye, center, up);
    let proj = Mat4::projection(-1.0 / (eye - center).norm());
    let vp = Mat4::viewport(width as f32 / 8.0, height as f32 / 8.0, width as f32 * 3.0 / 4.0, height as f32 * 3.0 / 4.0, 255.0);
    let mvp = vp.mul_mat(&proj).mul_mat(&view);

    for f in 0..model.faces.len() {
        let tri = model.tri(f);
        let world_normal = (tri[1] - tri[0]).cross(tri[2] - tri[0]).normalized();
        let intensity = world_normal.dot(light_dir);
        if intensity <= 0.0 {
            continue;
        }
        let pts = tri.map(|v| { let mut p = mvp.mul_point(v); p.z = -p.z; p });
        let c = (255.0 * intensity) as u8;
        raster::triangle_z(&mut canvas, &mut zbuf, pts, |_| Some([c, c, c]));
    }
    canvas.save(out)
}

/// Lesson 5: Gouraud shading via the shader pipeline.
fn lesson5_gouraud(width: u32, height: u32, out: &str) -> anyhow::Result<()> {
    use math::Vec3;
    use shader::{draw_model, GouraudShader, Pipeline};
    let model = Model::load(MODEL_PATH)?;
    let mut canvas = Canvas::new(width, height, [0, 0, 0]);
    let mut zbuf = vec![f32::INFINITY; (width * height) as usize];
    let pipeline = Pipeline::new(
        Vec3::new(1.0, 1.0, 3.0),
        Vec3::ZERO,
        Vec3::new(0.0, 1.0, 0.0),
        width,
        height,
    );
    let mut sh = GouraudShader::new(pipeline.clip_transform(), pipeline.light_dir);
    draw_model(&pipeline, &model, &mut sh, &mut canvas, &mut zbuf);
    canvas.save(out)
}

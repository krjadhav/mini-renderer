use crate::canvas::Canvas;
use crate::math::{Mat4, Vec2, Vec3};
use crate::model::Model;
use crate::shader::{draw_model, Pipeline, Shader};
use image::RgbImage;

pub struct Scene {
    model: Model,
    diffuse: RgbImage,
}

impl Scene {
    pub fn load() -> anyhow::Result<Self> {
        Ok(Self {
            model: Model::load("models/african_head.obj")?,
            diffuse: image::open("models/african_head_diffuse.png")?.into_rgb8(),
        })
    }

    pub fn render(&self, width: u32, height: u32) -> Canvas {
        let camera = Pipeline::new(
            Vec3::new(1., 1., 3.),
            Vec3::ZERO,
            Vec3::new(0., 1., 0.),
            width,
            height,
        );
        let mut shader = TextureShader {
            transform: camera.clip_transform(),
            diffuse: &self.diffuse,
            light: Vec3::new(1., 1., 1.5).normalized(),
            uv: [Vec2::default(); 3],
            normals: [Vec3::ZERO; 3],
        };
        let mut canvas = Canvas::new(width, height, [0; 3]);
        let mut depth = vec![f32::INFINITY; width as usize * height as usize];
        draw_model(&camera, &self.model, &mut shader, &mut canvas, &mut depth);
        canvas
    }
}

struct TextureShader<'a> {
    transform: Mat4,
    diffuse: &'a RgbImage,
    light: Vec3,
    uv: [Vec2; 3],
    normals: [Vec3; 3],
}

fn sample(image: &RgbImage, uv: Vec2) -> [u8; 3] {
    let texel = |u: f32, size: u32| ((u.clamp(0., 1.) * size as f32) as u32).min(size - 1);
    image
        .get_pixel(texel(uv.x, image.width()), texel(1. - uv.y, image.height()))
        .0
}

impl Shader for TextureShader<'_> {
    fn vertex(&mut self, model: &Model, face: usize, corner: usize) -> [f32; 4] {
        let index = model.faces[face][corner];
        self.uv[corner] = model.uvs[index.vt];
        self.normals[corner] = model.norms[index.vn];
        self.transform.mul_homogeneous(model.verts[index.v], 1.)
    }

    fn fragment(&self, bc: Vec3) -> Option<[u8; 3]> {
        let uv = self.uv[0] * bc.x + self.uv[1] * bc.y + self.uv[2] * bc.z;
        let n =
            (self.normals[0] * bc.x + self.normals[1] * bc.y + self.normals[2] * bc.z).normalized();
        let intensity = 0.18 + 0.82 * n.dot(self.light).max(0.);
        Some(sample(self.diffuse, uv).map(|v| (v as f32 * intensity) as u8))
    }
}

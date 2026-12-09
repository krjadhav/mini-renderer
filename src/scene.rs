use crate::canvas::Canvas;
use crate::math::{Mat4, Vec2, Vec3};
use crate::model::Model;
use crate::shader::{draw_model, Pipeline, Shader};
use crate::shadow::ShadowMap;
use image::RgbImage;

#[derive(Clone, Copy, PartialEq)]
pub enum Pass {
    Diffuse,
    Normal,
    Shadow,
    ShadowDepth,
    Occlusion,
}

pub struct Scene {
    normal_map: RgbImage,
    model: Model,
    diffuse: RgbImage,
}

impl Scene {
    pub fn load() -> anyhow::Result<Self> {
        Ok(Self {
            normal_map: image::open("models/african_head_nm_tangent.png")?.into_rgb8(),
            model: Model::load("models/african_head.obj")?,
            diffuse: image::open("models/african_head_diffuse.png")?.into_rgb8(),
        })
    }

    pub fn render(&self, width: u32, height: u32, pass: Pass) -> Canvas {
        let camera = Pipeline::new(
            Vec3::new(1., 1., 3.),
            Vec3::ZERO,
            Vec3::new(0., 1., 0.),
            width,
            height,
        );
        let light = Vec3::new(2.4, 2.0, 2.8);
        let shadows = matches!(pass, Pass::Shadow | Pass::ShadowDepth)
            .then(|| ShadowMap::new(&self.model, light, width.max(height)));
        if pass == Pass::ShadowDepth {
            return shadows.unwrap().image();
        }
        let mut shader = TextureShader {
            transform: camera.clip_transform(),
            diffuse: &self.diffuse,
            normal_map: (pass != Pass::Diffuse).then_some(&self.normal_map),
            tangent: Vec3::ZERO,
            bitangent: Vec3::ZERO,
            light,
            shadows: shadows.as_ref(),
            points: [Vec3::ZERO; 3],
            uv: [Vec2::default(); 3],
            normals: [Vec3::ZERO; 3],
        };
        let mut canvas = Canvas::new(width, height, [0; 3]);
        let mut depth = vec![f32::INFINITY; width as usize * height as usize];
        draw_model(&camera, &self.model, &mut shader, &mut canvas, &mut depth);
        if pass == Pass::Occlusion {
            return crate::ao::occlusion(
                &depth,
                width,
                height,
                camera.viewport.m[1][1] * 11f32.sqrt(),
            );
        }
        canvas
    }
}

struct TextureShader<'a> {
    transform: Mat4,
    diffuse: &'a RgbImage,
    normal_map: Option<&'a RgbImage>,
    tangent: Vec3,
    bitangent: Vec3,
    light: Vec3,
    shadows: Option<&'a ShadowMap>,
    points: [Vec3; 3],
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
        self.points[corner] = model.verts[index.v];
        self.uv[corner] = model.uvs[index.vt];
        self.normals[corner] = model.norms[index.vn];
        if corner == 2 && self.normal_map.is_some() {
            let [a, b, c] = model.tri(face);
            let u = self.uv[1] - self.uv[0];
            let v = self.uv[2] - self.uv[0];
            let sign = (u.x * v.y - u.y * v.x).signum();
            self.tangent = ((b - a) * v.y - (c - a) * u.y) * sign;
            self.bitangent = ((c - a) * u.x - (b - a) * v.x) * sign;
        }
        self.transform.mul_homogeneous(model.verts[index.v], 1.)
    }

    fn fragment(&self, bc: Vec3) -> Option<[u8; 3]> {
        let uv = self.uv[0] * bc.x + self.uv[1] * bc.y + self.uv[2] * bc.z;
        let n =
            (self.normals[0] * bc.x + self.normals[1] * bc.y + self.normals[2] * bc.z).normalized();
        let n = if let Some(map) = self.normal_map {
            let t = (self.tangent - n * n.dot(self.tangent)).normalized();
            let b = n.cross(t);
            let [x, y, z] = sample(map, uv).map(|v| v as f32 / 127.5 - 1.);
            (t * x + b * (y * b.dot(self.bitangent).signum()) + n * z).normalized()
        } else {
            n
        };
        let p = self.points[0] * bc.x + self.points[1] * bc.y + self.points[2] * bc.z;
        let visibility = self.shadows.map_or(1., |map| map.visibility(p));
        let direction = if self.shadows.is_some() {
            (self.light - p).normalized()
        } else {
            Vec3::new(1., 1., 1.5).normalized()
        };
        let intensity = 0.18 + 0.82 * n.dot(direction).max(0.) * visibility;
        Some(sample(self.diffuse, uv).map(|v| (v as f32 * intensity) as u8))
    }
}

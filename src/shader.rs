use crate::canvas::Canvas;
use crate::math::{Mat4, Vec3};
use crate::model::Model;
use crate::raster;

/// Camera + projection state shared by all shaders.
pub struct Pipeline {
    pub model_view: Mat4,
    pub projection: Mat4,
    pub viewport: Mat4,
    pub light_dir: Vec3,
}

impl Pipeline {
    pub fn new(eye: Vec3, center: Vec3, up: Vec3, width: u32, height: u32) -> Pipeline {
        Pipeline {
            model_view: Mat4::look_at(eye, center, up),
            projection: Mat4::projection(-1.0 / (eye - center).norm()),
            viewport: Mat4::viewport(
                width as f32 / 8.0,
                height as f32 / 8.0,
                width as f32 * 3.0 / 4.0,
                height as f32 * 3.0 / 4.0,
                255.0,
            ),
            light_dir: (eye - center).normalized(),
        }
    }

    /// Pre-divide transform. The viewport is applied AFTER the perspective
    /// divide — folding it into this matrix would scale its translation by w.
    pub fn clip_transform(&self) -> Mat4 {
        self.projection.mul_mat(&self.model_view)
    }

    /// Maps post-divide NDC coords to screen pixels.
    pub fn to_screen(&self, ndc: Vec3) -> Vec3 {
        let mut p = self.viewport.mul_point(ndc);
        p.z = ndc.z;
        p
    }
}

/// Minimal programmable pipeline: `vertex` returns the clip-space position
/// (pre-divide) and may stash varyings; `fragment` receives corrected
/// barycentric weights and returns a color or discards.
pub trait Shader {
    fn vertex(&mut self, model: &Model, face: usize, corner: usize) -> [f32; 4];
    fn fragment(&self, bc: Vec3) -> Option<[u8; 3]>;
}

pub fn draw_model<S: Shader>(
    pipeline: &Pipeline,
    model: &Model,
    shader: &mut S,
    canvas: &mut Canvas,
    zbuf: &mut [f32],
) {

    for face in 0..model.faces.len() {
        let mut clip = [[0.0f32; 4]; 3];
        for (corner, c) in clip.iter_mut().enumerate() {
            *c = shader.vertex(model, face, corner);
        }
        let mut pts = [Vec3::ZERO; 3];
        let mut w = [0.0f32; 3];
        for i in 0..3 {
            w[i] = clip[i][3];
            let ndc = Vec3::new(clip[i][0] / w[i], clip[i][1] / w[i], clip[i][2] / w[i]);
            pts[i] = pipeline.to_screen(ndc);
        }
        raster::triangle_shaded(canvas, zbuf, pts, w, |bc| shader.fragment(bc));
    }
}

/// Lesson 5: Gouraud shading — per-vertex diffuse intensity, interpolated.
pub struct GouraudShader {
    pub clip_transform: Mat4,
    pub light_dir: Vec3,
    intensity: [f32; 3],
}

impl GouraudShader {
    pub fn new(clip_transform: Mat4, light_dir: Vec3) -> Self {
        GouraudShader {
            clip_transform,
            light_dir,
            intensity: [0.0; 3],
        }
    }
}

impl Shader for GouraudShader {
    fn vertex(&mut self, model: &Model, face: usize, corner: usize) -> [f32; 4] {
        let fv = model.faces[face][corner];
        let normal = model.norms[fv.vn].normalized();
        self.intensity[corner] = normal.dot(self.light_dir).max(0.0);
        self.clip_transform.mul_homogeneous(model.verts[fv.v], 1.0)
    }

    fn fragment(&self, bc: Vec3) -> Option<[u8; 3]> {
        let i = bc.x * self.intensity[0] + bc.y * self.intensity[1] + bc.z * self.intensity[2];
        let c = (i.clamp(0.0, 1.0) * 255.0) as u8;
        Some([c, c, c])
    }
}

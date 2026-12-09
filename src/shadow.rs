use crate::canvas::Canvas;
use crate::math::{Mat4, Vec3};
use crate::model::Model;
use crate::shader::{draw_model, Pipeline, Shader};

struct DepthShader(Mat4);

impl Shader for DepthShader {
    fn vertex(&mut self, model: &Model, face: usize, corner: usize) -> [f32; 4] {
        self.0
            .mul_homogeneous(model.verts[model.faces[face][corner].v], 1.)
    }
    fn fragment(&self, _: Vec3) -> Option<[u8; 3]> {
        Some([0; 3])
    }
}

pub struct ShadowMap {
    view: Pipeline,
    clip: Mat4,
    size: u32,
    depths: Vec<f32>,
}

impl ShadowMap {
    pub fn new(model: &Model, light: Vec3, size: u32) -> Self {
        let view = Pipeline::new(light, Vec3::ZERO, Vec3::new(0., 1., 0.), size, size);
        let clip = view.clip_transform();
        let mut depths = vec![f32::INFINITY; size as usize * size as usize];
        let mut target = Canvas::new(size, size, [0; 3]);
        draw_model(
            &view,
            model,
            &mut DepthShader(clip),
            &mut target,
            &mut depths,
        );
        Self {
            view,
            clip,
            size,
            depths,
        }
    }

    pub fn visibility(&self, point: Vec3) -> f32 {
        let p = self.view.to_screen(self.clip.mul_point(point));
        let mut lit = 0.;
        for y in -1..=1 {
            for x in -1..=1 {
                let i = p.x.floor() as i32 + x;
                let j = p.y.floor() as i32 + y;
                if i < 0
                    || j < 0
                    || i >= self.size as i32
                    || j >= self.size as i32
                    || p.z <= self.depths[j as usize * self.size as usize + i as usize] + 0.00022
                {
                    lit += 1.;
                }
            }
        }
        lit / 9.
    }

    pub fn image(&self) -> Canvas {
        let mut canvas = Canvas::new(self.size, self.size, [0; 3]);
        let (min, max) = self
            .depths
            .iter()
            .copied()
            .filter(|z| z.is_finite())
            .fold((f32::INFINITY, f32::NEG_INFINITY), |(a, b), z| {
                (a.min(z), b.max(z))
            });
        for (i, &z) in self
            .depths
            .iter()
            .enumerate()
            .filter(|(_, z)| z.is_finite())
        {
            let value = (255. * (max - z) / (max - min)) as u8;
            canvas.set(
                (i % self.size as usize) as i32,
                (i / self.size as usize) as i32,
                [value; 3],
            );
        }
        canvas
    }
}

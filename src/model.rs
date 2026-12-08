use crate::math::{Vec2, Vec3};

/// One vertex of a face corner: positions, texture coordinate, normal.
#[derive(Clone, Copy, Debug)]
pub struct FaceVertex {
    pub v: usize,
    pub vt: usize,
    pub vn: usize,
}

/// Hand-rolled Wavefront OBJ parser. Chosen over `tobj` to keep the
/// dependency tree minimal and to mirror exactly the subset the
/// renderer consumes: v / vt / vn records and triangular faces in
/// f v/vt/vn form (polygon faces are fan-triangulated).
pub struct Model {
    pub verts: Vec<Vec3>,
    pub uvs: Vec<Vec2>,
    pub norms: Vec<Vec3>,
    /// Triangles, each with 3 corners.
    pub faces: Vec<[FaceVertex; 3]>,
}

impl Model {
    pub fn load(path: &str) -> anyhow::Result<Model> {
        let text = std::fs::read_to_string(path)?;
        let mut verts = Vec::new();
        let mut uvs = Vec::new();
        let mut norms = Vec::new();
        let mut faces = Vec::new();

        for (lineno, line) in text.lines().enumerate() {
            let line = line.trim();
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            let mut it = line.split_whitespace();
            let tag = it.next().unwrap();
            let parse_f32 = |s: Option<&str>| -> anyhow::Result<f32> {
                s.ok_or_else(|| anyhow::anyhow!("line {}: missing field", lineno + 1))?
                    .parse::<f32>()
                    .map_err(|e| anyhow::anyhow!("line {}: {e}", lineno + 1))
            };
            match tag {
                "v" => verts.push(Vec3::new(
                    parse_f32(it.next())?,
                    parse_f32(it.next())?,
                    parse_f32(it.next())?,
                )),
                "vt" => uvs.push(Vec2::new(parse_f32(it.next())?, parse_f32(it.next())?)),
                "vn" => norms.push(Vec3::new(
                    parse_f32(it.next())?,
                    parse_f32(it.next())?,
                    parse_f32(it.next())?,
                )),
                "f" => {
                    let mut corners = Vec::new();
                    for tok in it {
                        let mut parts = tok.split('/');
                        let idx = |p: Option<&str>| -> anyhow::Result<usize> {
                            match p {
                                Some(s) if !s.is_empty() => s
                                    .parse::<isize>()
                                    .map(|i| if i < 0 { i } else { i - 1 })
                                    .map(|i| i as usize)
                                    .map_err(|e| anyhow::anyhow!("line {}: {e}", lineno + 1)),
                                _ => Ok(usize::MAX),
                            }
                        };
                        corners.push(FaceVertex {
                            v: idx(parts.next())?,
                            vt: idx(parts.next())?,
                            vn: idx(parts.next())?,
                        });
                    }
                    for w in corners.windows(3) {
                        faces.push([w[0], w[1], w[2]]);
                    }
                }
                _ => {}
            }
        }

        Ok(Model {
            verts,
            uvs,
            norms,
            faces,
        })
    }

    pub fn tri(&self, face: usize) -> [Vec3; 3] {
        let f = &self.faces[face];
        [self.verts[f[0].v], self.verts[f[1].v], self.verts[f[2].v]]
    }
}

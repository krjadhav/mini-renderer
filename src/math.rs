use std::ops::{Add, Div, Index, IndexMut, Mul, Neg, Sub};

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Vec3 {
    pub x: f32,
    pub y: f32,
    pub z: f32,
}

impl Vec3 {
    pub const ZERO: Vec3 = Vec3::new(0.0, 0.0, 0.0);

    pub const fn new(x: f32, y: f32, z: f32) -> Self {
        Vec3 { x, y, z }
    }

    pub fn dot(self, other: Vec3) -> f32 {
        self.x * other.x + self.y * other.y + self.z * other.z
    }

    pub fn cross(self, other: Vec3) -> Vec3 {
        Vec3::new(
            self.y * other.z - self.z * other.y,
            self.z * other.x - self.x * other.z,
            self.x * other.y - self.y * other.x,
        )
    }

    pub fn norm(self) -> f32 {
        self.dot(self).sqrt()
    }

    pub fn normalized(self) -> Vec3 {
        let n = self.norm();
        if n == 0.0 {
            self
        } else {
            self / n
        }
    }
}

impl Add for Vec3 {
    type Output = Vec3;
    fn add(self, o: Vec3) -> Vec3 {
        Vec3::new(self.x + o.x, self.y + o.y, self.z + o.z)
    }
}

impl Sub for Vec3 {
    type Output = Vec3;
    fn sub(self, o: Vec3) -> Vec3 {
        Vec3::new(self.x - o.x, self.y - o.y, self.z - o.z)
    }
}

impl Neg for Vec3 {
    type Output = Vec3;
    fn neg(self) -> Vec3 {
        Vec3::new(-self.x, -self.y, -self.z)
    }
}

impl Mul<f32> for Vec3 {
    type Output = Vec3;
    fn mul(self, s: f32) -> Vec3 {
        Vec3::new(self.x * s, self.y * s, self.z * s)
    }
}

impl Mul<Vec3> for f32 {
    type Output = Vec3;
    fn mul(self, v: Vec3) -> Vec3 {
        v * self
    }
}

impl Div<f32> for Vec3 {
    type Output = Vec3;
    fn div(self, s: f32) -> Vec3 {
        Vec3::new(self.x / s, self.y / s, self.z / s)
    }
}

impl Index<usize> for Vec3 {
    type Output = f32;
    fn index(&self, i: usize) -> &f32 {
        match i {
            0 => &self.x,
            1 => &self.y,
            2 => &self.z,
            _ => panic!("Vec3 index out of range: {i}"),
        }
    }
}

impl IndexMut<usize> for Vec3 {
    fn index_mut(&mut self, i: usize) -> &mut f32 {
        match i {
            0 => &mut self.x,
            1 => &mut self.y,
            2 => &mut self.z,
            _ => panic!("Vec3 index out of range: {i}"),
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Vec2 {
    pub x: f32,
    pub y: f32,
}

impl Vec2 {
    pub const fn new(x: f32, y: f32) -> Self {
        Vec2 { x, y }
    }
}

impl Add for Vec2 {
    type Output = Vec2;
    fn add(self, o: Vec2) -> Vec2 {
        Vec2::new(self.x + o.x, self.y + o.y)
    }
}

impl Sub for Vec2 {
    type Output = Vec2;
    fn sub(self, o: Vec2) -> Vec2 {
        Vec2::new(self.x - o.x, self.y - o.y)
    }
}

impl Mul<f32> for Vec2 {
    type Output = Vec2;
    fn mul(self, s: f32) -> Vec2 {
        Vec2::new(self.x * s, self.y * s)
    }
}

/// Row-major 4x4 matrix. `m[row][col]`.
#[derive(Clone, Copy, Debug)]
pub struct Mat4 {
    pub m: [[f32; 4]; 4],
}

impl Mat4 {
    pub const IDENTITY: Mat4 = Mat4 {
        m: [
            [1.0, 0.0, 0.0, 0.0],
            [0.0, 1.0, 0.0, 0.0],
            [0.0, 0.0, 1.0, 0.0],
            [0.0, 0.0, 0.0, 1.0],
        ],
    };

    pub fn look_at(eye: Vec3, center: Vec3, up: Vec3) -> Mat4 {
        let z = (eye - center).normalized();
        let x = up.cross(z).normalized();
        let y = z.cross(x);
        let mut r = Mat4::IDENTITY;
        for i in 0..3 {
            r.m[0][i] = x[i];
            r.m[1][i] = y[i];
            r.m[2][i] = z[i];
        }
        r.m[0][3] = -x.dot(eye);
        r.m[1][3] = -y.dot(eye);
        r.m[2][3] = -z.dot(eye);
        r
    }

    pub fn projection(coeff: f32) -> Mat4 {
        let mut p = Mat4::IDENTITY;
        // Forward depth uses an infinite far plane and a 0.1-unit near plane.
        p.m[2][2] = coeff;
        p.m[2][3] = 0.1 * coeff;
        p.m[3][2] = coeff;
        p.m[3][3] = 0.0;
        p
    }

    pub fn viewport(x: f32, y: f32, w: f32, h: f32, depth: f32) -> Mat4 {
        let mut v = Mat4::IDENTITY;
        v.m[0][3] = x + w / 2.0;
        v.m[1][3] = y + h / 2.0;
        v.m[2][3] = depth / 2.0;
        v.m[0][0] = w / 2.0;
        v.m[1][1] = h / 2.0;
        v.m[2][2] = depth / 2.0;
        v
    }

    /// Transforms a point (w = 1); does NOT divide by w.
    pub fn mul_point(&self, p: Vec3) -> Vec3 {
        let v = self.mul_homogeneous(p, 1.0);
        Vec3::new(v[0] / v[3], v[1] / v[3], v[2] / v[3])
    }

    /// Transforms a direction (w = 0), no perspective divide.
    pub fn mul_direction(&self, d: Vec3) -> Vec3 {
        let v = self.mul_homogeneous(d, 0.0);
        Vec3::new(v[0], v[1], v[2])
    }

    pub fn mul_homogeneous(&self, p: Vec3, w: f32) -> [f32; 4] {
        let a = [p.x, p.y, p.z, w];
        let mut out = [0.0f32; 4];
        for (i, o) in out.iter_mut().enumerate() {
            *o = self.m[i][0] * a[0]
                + self.m[i][1] * a[1]
                + self.m[i][2] * a[2]
                + self.m[i][3] * a[3];
        }
        out
    }

    /// Transforms a 2D texture coordinate (w = 0, z = 0).
    pub fn mul_uv(&self, uv: Vec2) -> Vec2 {
        let v = self.mul_homogeneous(Vec3::new(uv.x, uv.y, 0.0), 0.0);
        Vec2::new(v[0], v[1])
    }

    pub fn transpose(&self) -> Mat4 {
        let mut t = [[0.0f32; 4]; 4];
        for i in 0..4 {
            for j in 0..4 {
                t[i][j] = self.m[j][i];
            }
        }
        Mat4 { m: t }
    }

    pub fn inverse(&self) -> Mat4 {
        // Gauss-Jordan elimination on [self | I].
        let mut a = [[0.0f32; 8]; 4];
        for i in 0..4 {
            for j in 0..4 {
                a[i][j] = self.m[i][j];
            }
            a[i][4 + i] = 1.0;
        }
        for col in 0..4 {
            let mut pivot = col;
            for row in (col + 1)..4 {
                if a[row][col].abs() > a[pivot][col].abs() {
                    pivot = row;
                }
            }
            assert!(a[pivot][col].abs() > 1e-12, "matrix is singular");
            a.swap(col, pivot);
            let d = a[col][col];
            for j in 0..8 {
                a[col][j] /= d;
            }
            for row in 0..4 {
                if row == col {
                    continue;
                }
                let f = a[row][col];
                for j in 0..8 {
                    a[row][j] -= f * a[col][j];
                }
            }
        }
        let mut inv = [[0.0f32; 4]; 4];
        for i in 0..4 {
            for j in 0..4 {
                inv[i][j] = a[i][4 + j];
            }
        }
        Mat4 { m: inv }
    }

    pub fn mul_mat(&self, o: &Mat4) -> Mat4 {
        let mut r = [[0.0f32; 4]; 4];
        for i in 0..4 {
            for j in 0..4 {
                for k in 0..4 {
                    r[i][j] += self.m[i][k] * o.m[k][j];
                }
            }
        }
        Mat4 { m: r }
    }
}

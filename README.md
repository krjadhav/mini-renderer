# mini-renderer: A software renderer in Rust

| Triangle edges | Lighting at each vertex | Textures and cast shadows |
| --- | --- | --- |
| ![White wireframe outlining the head mesh](renders/lesson-01-line.png) | ![Smooth grayscale shading across the face](renders/lesson-05-shader.png) | ![Textured head lit from above and to one side](renders/lesson-07-shadow.png) |

Having worked at a gaming company, I found 3D graphics APIs quite intimidating and have wanted to learn about them for some time now. I've used graphics libraries like OpenGL and Vulkan in the past, but what was going on under the hood felt very abstracted away and I wanted to understand the nitty-gritty details of 3D rendering. In order to investigate how it works, I developed my own software renderer to get an overview of how such libraries work.

### Shader Pipeline

A simplified OpenGL pipeline looks like this.

```mermaid
flowchart TD
    A[Vertex Data] --> B[Vertex Shader] --> C[Primitive Assembly]
    C --> D[Clipping] --> E[Perspective Divide and Viewport Transform]
    E --> F[Rasterizer] --> G[Fragment Shader] --> H[Depth and Stencil Tests]
    H --> I[Color Buffer Blending] --> J[Dithering] --> K[Framebuffer]
```

We’ll be skipping over some steps, but we are interested in the vertex shader and fragment shader steps. For each vertex we draw, we transform the vertex first by calling the pipeline’s vertex shader. Then in the rasterization step, we execute the fragment shader to get the specific pixel color. In mini-renderer, the [`Shader` trait](src/shader.rs) represents these two steps.

```rust
pub trait Shader {
    fn vertex(&mut self, model: &Model, face: usize, corner: usize) -> [f32; 4];
    fn fragment(&self, bc: Vec3) -> Option<[u8; 3]>;
}
```

The vertex shader looks up a vertex by face and corner in the [model](src/model.rs). The fragment shader returns an RGB color or `None` to discard the fragment.

Like OpenGL, the vertex shader uses **homogeneous** coordinates. Graphics code uses them so that 4-by-4 matrices can perform the various transformations. They matter if users want projection transformations.

To convert the 4D vector into ℝ³, divide the first three coordinates by the fourth.

`(x, y, z, w) → (x/w, y/w, z/w)`

With this pipeline, the next step is to create a set of vertex data. To see where the three vertices end up, we can start with the same screen transformation we use in lesson 2.

```rust
let (width, height) = (160, 160);
let mut canvas = Canvas::new(width, height, [0, 0, 0]);
let vertices = [
    Vec3::new(-0.5, -0.5, 0.0),
    Vec3::new( 0.5, -0.5, 0.0),
    Vec3::new( 0.0,  0.5, 0.0),
];
```

For the vertices’ position data we use normalized device coordinates (NDC). Using NDC simplifies rendering for the user. For our image we have a grid of 160 × 160 pixels, but we don’t want our end user to have to worry about transforming data to their desired viewport. In NDC, x and y both range from −1 to 1. Before we draw to the screen we can simply convert between spaces.

```rust
let to_screen = |v: Vec3| {
    Vec3::new(
        (v.x + 1.0) * (width as f32 - 1.0) / 2.0,
        (v.y + 1.0) * (height as f32 - 1.0) / 2.0,
        v.z,
    )
};
let pts = vertices.map(to_screen);
```

With our vertex data in screen coordinates we can use the [`Canvas::set` method](src/canvas.rs) to draw a pixel at each vertex.

```rust
for p in pts {
    canvas.set(p.x as i32, p.y as i32, [255, 255, 255]);
}
```

This gives us three white dots.

![Three vertices on a black canvas](renders/points.png)

### Drawing Triangles

With the framework set up, it is time to actually draw something interesting. Luckily, drawing triangles turns out to be quite simple. We can simply iterate through each pixel. If the pixel is inside the triangle then we draw the pixel. To optimize this, we can only check pixels within a bounding box of the triangle.

Consider the following algorithm taking in 3 points in screen coordinates.

```rust
for y in min_y..=max_y {
    for x in min_x..=max_x {
        if let Some(bc) = barycentric(
            a.x, a.y, b.x, b.y, c.x, c.y,
            x as f32 + 0.5, y as f32 + 0.5,
        ) {
            if bc.x >= 0.0 && bc.y >= 0.0 && bc.z >= 0.0 {
                canvas.set(x, y, shade(bc));
            }
        }
    }
}
```

Now the obvious question is how do we know if our point is inside the triangle? We can make use of barycentric coordinates. For our application, barycentric coordinates provide a way to represent a point as a weighted sum of the triangle’s vertices. For a triangle ABC and point P, we want weights α, β, γ such that P = αA + βB + γC and α + β + γ = 1. With this, as long as all three weights are non-negative the point lies within the triangle.

```rust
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
```

I’ll skip over the math behind this function. If you are interested, you can substitute γ = 1 − α − β into the equations for x and y, leaving you with two equations and two unknowns. If the three vertices lie on a line, the triangle has no area and the function returns `None`.

With this, we can finally draw our triangle.

```rust
raster::triangle(&mut canvas, pts, |_| [255, 255, 255]);
```

Here’s the result.

![A solid white triangle](renders/triangle.png)

### Extending our Pipeline

Right now our triangle has a solid color. If we want our fragment shader to do more than return a solid color, we need a way to pass data from the vertex shader to the fragment shader.

In lesson 5, `GouraudShader` stores a light intensity for each of the three vertices.

```rust
fn vertex(&mut self, model: &Model, face: usize, corner: usize) -> [f32; 4] {
    let fv = model.faces[face][corner];
    let normal = model.norms[fv.vn].normalized();
    self.intensity[corner] = normal.dot(self.light_dir).max(0.0);
    self.clip_transform.mul_homogeneous(model.verts[fv.v], 1.0)
}
```

For our triangle, let’s give each vertex a color instead. We’ll use red for the bottom left, green for the bottom right and blue for the top.

In order to get our new pipeline working, there’s one slight problem to tackle first. The pipeline runs the vertex shader once per vertex, but the fragment shader once per pixel. What vertex data is passed to what fragment?

The answer is all of them! More specifically, we linearly interpolate the colors of all three vertices for each pixel. Since each vertex contributes just one color channel, we can use the three barycentric weights directly as the red, green and blue intensities.

```rust
raster::triangle(&mut canvas, pts, |bc| {
    [(255.0 * bc.x) as u8, (255.0 * bc.y) as u8, (255.0 * bc.z) as u8]
});
```

Now our triangle is fully colored!

![Red, green and blue blended across the triangle](renders/triangle-rgb.png)

In lesson 5, the [rasterizer](src/raster.rs) corrects the weights for perspective before passing them to the fragment shader. We use the same idea to interpolate the three light intensities.

```rust
fn fragment(&self, bc: Vec3) -> Option<[u8; 3]> {
    let i = bc.x * self.intensity[0] + bc.y * self.intensity[1] + bc.z * self.intensity[2];
    let c = (i.clamp(0.0, 1.0) * 255.0) as u8;
    Some([c, c, c])
}
```

### Adding Depth

Right now our renderer has a draw order problem. If a triangle in the back is drawn after one in the front, the wrong triangle will be drawn. We see this in action when trying to draw a more complex model such as the [head scan](models/LICENSE-african-head.txt). For both images below, I lit both sides of each triangle so we can see where the back of the head shows through the face.

![Triangles from the back of the head obscure the nose and mouth](renders/head-no-depth.png)

We can correct this with a z-buffer. A z-buffer is a simple concept. When we draw a pixel to the screen, we record its z-value, i.e., its depth. In lesson 3, larger z-values are closer to the camera. If the current pixel’s z-value is greater than or equal to what we are trying to render, we stop drawing that pixel. We just have to remember to reset each pixel of the z-buffer to −∞ before we start drawing.

This requires a slight alteration to our triangle drawing. We now need to pass in a z-value and use our barycentric coordinates to calculate the z-value of each pixel.

```rust
let z = pts[0].z * bc.x + pts[1].z * bc.y + pts[2].z * bc.z;
let idx = y as usize * canvas.width as usize + x as usize;
if z <= zbuf[idx] {
    continue;
}
if let Some(color) = shade(bc) {
    zbuf[idx] = z;
    canvas.set(x, y, color);
}
```

The `triangle_z` function skips the pixel if the stored depth is greater than or equal to the new depth. Otherwise, if `shade` returns a color, we update the z-buffer and draw the pixel.

With this simple adjustment our head model is now rendering correctly!

![The nearest triangles define the nose, lips and chin](renders/head-depth.png)

To render lesson 3 with backface culling enabled, run this command from the repository root.

```sh
cargo run --locked --release -- --lesson 3 --out portrait.png
```

### Textures and Cast Shadows

How do we get from a gray head to the portrait at the top of this page? When we colored our triangle, we gave each vertex a color. This time we give each corner of the triangle a pair of coordinates, `u` and `v`, that tell us where to look up the color in the [diffuse texture](models/african_head_diffuse.png).

In lesson 6, we use our perspective-corrected barycentric weights to interpolate these coordinates. The [fragment shader](src/scene.rs) can then look up the color at that point in the texture.

```rust
let uv = self.uv[0] * bc.x + self.uv[1] * bc.y + self.uv[2] * bc.z;
let color = sample(self.diffuse, uv);
```

In lesson 6b, we use the same coordinates to look up a direction in a second texture, the [normal map](models/african_head_nm_tangent.png). We use this direction to adjust the surface normal at each pixel before calculating how much light falls on it. Take a look at the creases in the lips. We can see the light catching them even though we haven’t added a single triangle.

| Diffuse texture | Diffuse texture and normal map |
| --- | --- |
| ![Head shaded using the normals from the mesh](renders/lesson-06-texture.png) | ![Fine detail on the lips and skin from the normal map](renders/lesson-06b-normal.png) |

There’s one problem left. A point on the neck can face the light, but what if the chin is in the way?

We can use our z-buffer again. In lesson 7, we first draw the head from the light’s point of view and save the depth of the nearest surface at each pixel. This gives us a [shadow map](src/shadow.rs). In the image below, the brighter parts are closer to the light.

| Shadow map | Textures and cast shadows |
| --- | --- |
| ![Depth of the head as seen from the light](renders/lesson-07-shadowmap.png) | ![The chin casts a shadow on the neck](renders/lesson-07-shadow.png) |

Now we draw the head from the camera’s point of view. For each pixel, we work out where the corresponding point on the head would appear in the shadow map. If the light sees the chin at that position and our point on the neck is farther away, the point is in shadow.

To soften the edges of the shadow, we repeat this depth test over a 3 × 3 square in the shadow map. If six of the nine tests pass, we keep two thirds of the direct light. We call this fraction `visibility`.

```rust
let intensity = 0.18 + 0.82 * n.dot(direction).max(0.) * visibility;
Some(sample(self.diffuse, uv).map(|v| (v as f32 * intensity) as u8))
```

Even in full shadow, we keep 18% of the texture color so we can still make out the features of the face.

To render the portrait at the top of this page, run the following command.

```sh
cargo run --locked --release -- --lesson 7 --width 600 --height 600 --out portrait.png
```

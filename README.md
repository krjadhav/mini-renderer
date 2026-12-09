# Mini Renderer

Mini Renderer turns a 3D head scan into a PNG, one triangle at a time, on the CPU. Eight runnable Rust lessons draw the same mesh, so you can follow what changes when the renderer fills the wireframe, lights the skin, and casts a shadow under the nose.

| Triangle edges | Lighting at each vertex | Textures and cast shadows |
| --- | --- | --- |
| ![White wireframe outlining the head mesh](renders/lesson-01-line.png) | ![Smooth grayscale shading across the face](renders/lesson-05-shader.png) | ![Textured head lit from above and to one side](renders/lesson-07-shadow.png) |

## Render the portrait

From the repository root, run this command with a current stable Rust toolchain. Cargo builds the renderer, loads the bundled model and textures, and writes the rightmost portrait to `portrait.png`.

```sh
cargo run --locked --release -- --lesson 7 --width 600 --height 600 --out portrait.png
```

Choose another lesson below to render a different stage. The default size is 800 × 800. The reference images use that size for lessons 1–3 and 600 × 600 for the later lessons.

## Follow a triangle through the renderer

| Lesson | What to look for | Reference render |
| --- | --- | --- |
| `1` | Bresenham’s line algorithm traces the three edges of each triangle. | [Wireframe](renders/lesson-01-line.png) |
| `2` | The renderer culls back-facing triangles and fills each remaining face with a distinct color. | [Filled triangles](renders/lesson-02-triangle-flat.png) |
| `3` | A depth buffer keeps the nearest surface at each pixel. Each triangle gets one shade of gray from its angle to the light. | [Depth-tested shading](renders/lesson-03-zbuffer.png) |
| `4` | The camera moves above and to one side. Perspective makes nearer features appear larger. | [Perspective](renders/lesson-04-perspective.png) |
| `5` | Gouraud shading computes light at each vertex and blends the values across each triangle, smoothing the facets on the cheeks. | [Vertex lighting](renders/lesson-05-shader.png) |
| `6` or `6a` | Perspective-correct texture coordinates wrap the skin color around the face. | [Diffuse texture](renders/lesson-06-texture.png) |
| `6b` | A normal map varies the surface direction used for lighting. Compare the detail on the lips with lesson 6. | [Normal mapping](renders/lesson-06b-normal.png) |
| `7-depth` | The renderer draws the mesh from the light’s position. Brighter pixels mark surfaces closer to the light. | [Shadow map](renders/lesson-07-shadowmap.png) |
| `7` | The shader checks nine neighboring depths in the shadow map to soften the edges of cast shadows. | [Shadowed portrait](renders/lesson-07-shadow.png) |
| `8` | Screen-space ambient occlusion samples depth in eight directions. The grayscale mask darkens where nearby surfaces block more light. | [Occlusion mask](renders/lesson-08-ssao.png) |

## Trace the code

The [OBJ loader](src/model.rs) reads the positions, texture coordinates, and normals the renderer needs from the bundled mesh. Start with the wireframe loop in [main.rs](src/main.rs), then follow a triangle into the [rasterizer](src/raster.rs). From lesson 5 onward, the [shader pipeline](src/shader.rs) separates work done once per vertex from work done at each covered pixel.

For a camera debugging example, compare the [projection bug](renders/bloopers/lesson-04-projection-w.png) with the [corrected render](renders/lesson-04-perspective.png). An extra constant in the projection matrix changed the divisor used to turn camera coordinates into screen positions, changing the apparent size of the head.

## Planned terminal output

The planned terminal variant will draw a rotating mesh with truecolor half-block characters. Each character cell can show two vertically adjacent pixels, one in the foreground color and one in the background color. The current command-line renderer writes still images.

## Model and textures

The head scan and texture maps come from Dmitry V. Sokolov’s Tiny Renderer course materials. The bundled textures were converted from TGA to PNG. [Model files](models/) · [Asset license](models/LICENSE-african-head.txt)

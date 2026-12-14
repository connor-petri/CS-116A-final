# Ray-Marched Atmosphere Shader

CS 116A final project, Fall 2026. Connor Petri (solo). Instructor: Kevin M. Smith.

A single-scattering Rayleigh and Mie atmosphere added to my course ray tracer. Planets are built at true scale in kilometres, so the same code renders the sky from 10 km above the ground at any time of day and the glowing limb from orbit. Changing only the atmosphere's parameters turns Earth into Mars. The sun is an emissive textured sphere with a bloom pass and an exposure tone map.

![Sunrise from 10 km above the Earth](img/sunrise.png)

*Hero image: `img/sunrise.png`. Sunrise from 10 km up. No sky colours are chosen by hand.*

## Build and run

Requires a stable Rust toolchain with edition 2024 support (Rust 1.85 or newer; tested with 1.99.0 on Fedora 44).

```sh
git clone https://github.com/connor-petri/cs116a-final.git
cd cs116a-final
cargo run --release
```

The program takes no arguments. It renders all three scenes and overwrites the 17 PNGs in `img/`. It must be run from the repository root, because asset and output paths are relative. The full run takes about 24 seconds on the hardware listed under Measurement.

```sh
cargo test --release    # 51 unit tests
```

On Linux the `minifb` dependency may need the X11 and Wayland development packages installed before it will compile.

## Lectures this builds on

| Lecture | How it is used | Where |
|---|---|---|
| Texture Mapping | Equirectangular lookup with bilinear filtering for the planet, moon and sun maps | `src/texture.rs` |
| Image-Based Lighting | A star environment map returned on a ray miss and looked up by direction, plus exposure control and a tone map | `src/camera.rs` (`trace`, `tonemap`) |
| Sampling | The scattering integral is estimated numerically: 16 midpoint samples along the view ray, each with 8 samples toward the sun | `src/atmosphere.rs` (`march`) |
| Meshes, Mesh Rendering, BVH | The car scene: OBJ loading, triangle intersection and a per-mesh BVH | `src/mesh.rs` |

Refraction is not part of this project.

## Where the technique lives

| File | Function | What it does |
|---|---|---|
| `src/atmosphere.rs` | `Atmosphere::march` | The single-scattering integral. Returns in-scattered light `L_in` and transmittance `T` for one ray |
| | `densities` | Exponential density falloff with altitude for Rayleigh and Mie particles |
| | `phase_rayleigh`, `phase_mie` | Rayleigh and Henyey-Greenstein phase functions |
| | `sphere_roots` | Ray and sphere intersection, written to stay accurate at planetary distances |
| | `earth_like`, `martian` | The two parameter sets |
| `src/camera.rs` | `trace` | Composites each atmosphere over what the ray saw: `L = T * L_surface + L_in` |
| | `bloom`, `gaussian_blur` | Bright pass and three separable Gaussian layers, run before the tone map |
| | `tonemap` | `1 - exp(-E * L)` with exposure `E` |
| | `surface_bias` | The scaled epsilon for secondary rays (see Known bug) |
| | `ray_for_pixel` | Builds ray directions from the camera basis alone, so precision holds at the sun's distance |
| `src/shape.rs` | `Shape::atmosphere` | A sphere can carry an optional atmosphere |
| `src/material.rs` | `with_emission` | Emissive material used for the sun |
| `src/main.rs` | `earth_scene`, `mars_scene`, `car_scene` | Scene and camera setup |

## Rendered images

All images are 1920x1080 PNG in `img/`.

### Before and after

Same camera, same scene. The before image is the base renderer, kept in `img/gallery/`.

| Base renderer: `img/gallery/earth-1.png` | With atmosphere: `img/earth-1.png` |
|---|---|
| ![Earth without atmosphere](img/gallery/earth-1.png) | ![Earth with atmosphere](img/earth-1.png) |

The atmosphere adds the blue haze over the surface, the bright limb and the soft edge between day and night.

### Earth

| | |
|---|---|
| ![Sunrise](img/sunrise.png) `sunrise.png` | ![9 am](img/9am.png) `9am.png` |
| ![Noon](img/noon.png) `noon.png` | ![3 pm](img/3pm.png) `3pm.png` |
| ![Sunset](img/sunset.png) `sunset.png` | ![Sun from 400 km](img/sun.png) `sun.png` |
| ![North pole](img/earth-2.png) `earth-2.png` | ![Night side](img/earth-3.png) `earth-3.png` |
| ![Low orbit](img/earth-4.png) `earth-4.png` | ![Sun close up](img/sun-orbit.png) `sun-orbit.png` |

### Mars

| | |
|---|---|
| ![Mars from orbit](img/mars-orbit.png) `mars-orbit.png` | ![Mars sunrise](img/mars-sunrise.png) `mars-sunrise.png` |
| ![Sun from Mars orbit](img/mars-sun.png) `mars-sun.png` | |

### Base renderer scene

The mesh and BVH work from earlier stages, kept running alongside the atmosphere.

| | |
|---|---|
| ![Car, view 1](img/camera-1.png) `camera-1.png` | ![Car, view 3](img/camera-3.png) `camera-3.png` |
| ![Car, view 4](img/camera-4.png) `camera-4.png` | |

Earlier stage renders are in `img/gallery/`.

## Known bug and its fix: shadow acne at planetary scale

The first atmosphere renders covered the lit side of the Earth in dark speckles. Shadow and reflection rays were started a fixed `1e-3` off the surface. That works in a scene 50 units across, but an `f32` holds about 7 significant digits, so at a radius of 6371 km the rounding error in a hit point is larger than the offset and the shadow ray hits the surface it started from.

The fix is `surface_bias` in `src/camera.rs`, which scales the offset with the hit point's distance from the origin and never goes below the old value:

```rust
fn surface_bias(p: Vec3) -> f32 {
    (p.abs().max_element() * 1e-5).max(1e-3)
}
```

| Bug: `img/bug-acne.png` | Fixed: `img/earth-1.png` |
|---|---|
| ![Shadow acne on the Earth](img/bug-acne.png) | ![Earth after the fix](img/earth-1.png) |

The bug image is the first atmosphere render (commit `5244a46`). The fix is commit `79c8960`.

## Measurement

Cost of the atmosphere on the orbit view (`earth-1.png`), render time only, excluding texture loading and PNG encoding:

| | Time |
|---|---|
| Atmosphere off | 0.14 s |
| Atmosphere on | 0.44 s |

Conditions:

- Resolution 1920x1080, 1 sample per pixel
- 16 view samples and 8 light samples per view sample in the atmosphere march
- 0 triangles in this scene (three spheres: Earth, moon, sun) and one point light
- 24 threads (rayon default, one row of pixels per task)
- AMD Ryzen AI 9 HX 370, Fedora 44, Rust 1.99.0, `--release`
- Single run each

Other timings from the same run: the ground-level views, where every pixel marches through air, take 1.0 to 1.1 s each. The car scene (165,276 triangles, BVH on) takes 1.2 to 1.7 s per view. All 17 images render in 23.8 s wall time including asset loading.

## Video

5-minute narrated video: **TODO: paste the Canvas link here.**

## Poster

`poster/poster.pdf` (source: `poster/poster.pptx`).

## Academic references

1. T. Nishita, T. Sirai, K. Tadamura and E. Nakamae. "Display of the Earth Taking into Account Atmospheric Scattering." *Proceedings of SIGGRAPH '93*, pp. 175-182, 1993. https://doi.org/10.1145/166117.166140
   Used for: the single-scattering model in `Atmosphere::march`, with the shell geometry, exponential densities, optical depth and the planet's shadow.
2. G. Spencer, P. Shirley, K. Zimmerman and D. P. Greenberg. "Physically-Based Glare Effects for Digital Images." *Proceedings of SIGGRAPH '95*, pp. 325-334, 1995. https://doi.org/10.1145/218380.218466
   Used for: the bloom pass in `bloom`, which imitates the glare a lens spreads around a very bright source.
3. S. O'Neil. "Accurate Atmospheric Scattering." In *GPU Gems 2*, chapter 16, Addison-Wesley, 2005. https://developer.nvidia.com/gpugems/gpugems2/part-ii-shading-lighting-and-shadows/chapter-16-accurate-atmospheric-scattering
   Used for: the nested sampling loops in `march` (samples along the view ray, each with a short march toward the sun).

### Other resources

These were used to learn and do not count toward the three.

- Scratchapixel, "Simulating the Colors of the Sky." https://www.scratchapixel.com/lessons/procedural-generation-virtual-worlds/simulating-sky
- LearnOpenGL, "Bloom." https://learnopengl.com/Advanced-Lighting/Bloom
- Catlike Coding, "Bloom." https://catlikecoding.com/unity/tutorials/advanced-rendering/bloom/
- Kalogirou, "How to do good bloom for HDR rendering." https://kalogirou.net/2006/05/20/how-to-do-good-bloom-for-hdr-rendering/
- Wikipedia: Gaussian blur, Rec. 709 (luminance weights), Bloom (shader effect)

## History

This repository was extracted from my course repository so that it holds only the renderer. Commit dates and messages are the originals, from the first ray assignment on 2026-09-09 onward.

## Third-party assets

| Asset | Source | Licence |
|---|---|---|
| `earth_daymap_4k.png`, `moon_4k.png`, `mars_4k.png`, `stars_milky_way_4k.png` | Solar System Scope, https://www.solarsystemscope.com/textures/ | CC BY 4.0 |
| `sun.png`, `sun.jpg`, `mars.jpg`, `venus.jpg` | **TODO: confirm source** (not listed in `assets/TEXTURES.md`) | **TODO** |
| `SR17.obj`, `SR17-reduced.obj` | Spartan Racing (SJSU Formula SAE), 2026 car | **TODO: confirm credit** |
| `vase.obj`, `trumpet.obj` | **TODO: source** | **TODO** |

Texture layout and the UV convention are documented in `assets/TEXTURES.md`.

## Limitations

- Single scattering only, so twilight and the night side of the terminator are darker than in reality.
- One sample per pixel, with no anti-aliasing.
- The sun lights the scene as a point light; the visible disc is a separate emissive sphere.
- Venus was planned but not completed.

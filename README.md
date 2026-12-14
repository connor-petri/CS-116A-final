# Ray-Marched Atmosphere Shader

CS 116A final project, Fall 2026. Connor Petri (solo). Instructor: Kevin M. Smith.

A single-scattering Rayleigh and Mie atmosphere added to my ray tracer.

![Sunrise from 10 km above the Earth](img/sunrise.png)

*Hero image: `img/sunrise.png`*

## Build and run

```sh
git clone https://github.com/connor-petri/cs116a-final.git
cd cs116a-final
cargo run --release
```

The program takes no arguments. It renders all three scenes and overwrites the 17 PNGs in `img/`. It must be run from the repository root, because asset and output paths are relative. The full run takes about 24 seconds on the hardware listed under Measurement.

On Linux the `minifb` dependency may need the X11 and Wayland development packages installed before it will compile.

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


## Known bug and its fix: shadow acne

The shadow acne bug from the original sphere lighting assignment came back since my fix didn't work on a planetary scale, so I made the shadow rays start higher up off of the surface of the sphere.

| Bug: `img/bug-acne.png` | Fixed: `img/earth-1.png` |
|---|---|
| ![Shadow acne on the Earth](img/bug-acne.png) | ![Earth after the fix](img/earth-1.png) |


## Video

5-minute narrated video: **TODO: paste the Canvas link here.**

## Poster

`poster/poster.pdf` (source: `poster/poster.pptx`).

## Academic references

1. T. Nishita, T. Sirai, K. Tadamura and E. Nakamae. "Display of the Earth Taking into Account Atmospheric Scattering." *Proceedings of SIGGRAPH '93*, pp. 175-182, 1993. https://doi.org/10.1145/166117.166140
2. G. Spencer, P. Shirley, K. Zimmerman and D. P. Greenberg. "Physically-Based Glare Effects for Digital Images." *Proceedings of SIGGRAPH '95*, pp. 325-334, 1995. https://doi.org/10.1145/218380.218466
3. S. O'Neil. "Accurate Atmospheric Scattering." In *GPU Gems 2*, chapter 16, Addison-Wesley, 2005. https://developer.nvidia.com/gpugems/gpugems2/part-ii-shading-lighting-and-shadows/chapter-16-accurate-atmospheric-scattering

### Other resources
- Scratchapixel, "Simulating the Colors of the Sky." https://www.scratchapixel.com/lessons/procedural-generation-virtual-worlds/simulating-sky
- LearnOpenGL, "Bloom." https://learnopengl.com/Advanced-Lighting/Bloom
- Catlike Coding, "Bloom." https://catlikecoding.com/unity/tutorials/advanced-rendering/bloom/
- Kalogirou, "How to do good bloom for HDR rendering." https://kalogirou.net/2006/05/20/how-to-do-good-bloom-for-hdr-rendering/
- Wikipedia: Gaussian blur, Rec. 709 (luminance weights), Bloom (shader effect)


## Third-party assets

`earth_daymap_4k.png`, `moon_4k.png`, `mars_4k.png`, `stars_milky_way_4k.png` | Solar System Scope, https://www.solarsystemscope.com/textures/

## Limitations

- Single scattering only, so twilight and the night side of the terminator are darker than in reality.
- One sample per pixel, with no anti-aliasing.
- The sun lights the scene as a point light; the visible disc is a separate emissive sphere.
- Venus was planned but not completed.

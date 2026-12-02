// camera.rs
// Author: Connor Petri
// CS-116A
use glam::Vec3;
use crate::ray::Ray;
use crate::scene::Scene;
use image::{ImageBuffer, Rgba};
use crate::shape::Hit;
use crate::material::Material;
use crate::texture::sphere_uv;

use rayon::prelude::*;

// RGBA ~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct RGBA {
    pub r: f32,
    pub g: f32,
    pub b: f32,
    pub a: f32
}

impl RGBA {
    pub fn new(r: f32, g: f32, b: f32, a: f32) -> Self {
        Self { r, g, b, a }
    }

    pub fn to_bytes(&self) -> [u8; 4] {
        let q = |c: f32| (c.clamp(0.0, 1.0) * 255.0).round() as u8;
        [q(self.r), q(self.g), q(self.b), q(self.a)]
    }
}

impl std::ops::Add for RGBA {
    type Output = RGBA;
    fn add(self, o: RGBA) -> RGBA {
        RGBA::new(self.r + o.r, self.g + o.g, self.b + o.b, 1.0)
    }
}

impl std::ops::Mul for RGBA {
    type Output = RGBA;
    fn mul(self, o: RGBA) -> RGBA {
        RGBA::new(self.r * o.r, self.g * o.g, self.b * o.b, 1.0)
    }
}

impl std::ops::Mul<f32> for RGBA {
    type Output = RGBA;
    fn mul(self, s: f32) -> RGBA {
        RGBA::new(self.r * s, self.g * s, self.b * s, 1.0)
    }
}

// ViewPlane ~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

#[derive(Debug, Clone)]
pub struct ViewPlane {
    width_px:          u32,
    height_px:         u32,
    fov:               f32,
    buffer:            Vec<RGBA>,
}

impl ViewPlane {
    pub fn new(width_px: u32, height_px: u32, fov_deg: f32) -> Self {
        let len = (width_px * height_px) as usize;
        Self { 
            width_px, 
            height_px, 
            fov: fov_deg.to_radians(), 
            buffer: vec![RGBA::default(); len],
        }
    }

    pub fn fov_deg(&self) -> f32 {
        self.fov.to_degrees()
    }

    pub fn fov_rad(&self) -> f32 {
        self.fov
    }

    pub fn aspect_ratio(&self) -> f32 {
        self.width_px as f32 / self.height_px as f32
    }
    
    pub fn index(&self, x: u32, y: u32) -> usize {
        debug_assert!(x < self.width_px && y < self.height_px);
        (y * self.width_px + x) as usize
    }

    pub fn pixel(&self, x: u32, y: u32) -> RGBA {
        self.buffer[self.index(x, y)]
    }

    pub fn set_pixel(&mut self, x: u32, y: u32, color: RGBA) {
        let i = self.index(x, y);
        self.buffer[i] = color;
    }

    pub fn save_png(&self, path: &str) -> image::ImageResult<()> {
        let bytes: Vec<u8> = self.buffer.par_iter().flat_map(|c| c.to_bytes()).collect();
        let img: ImageBuffer<Rgba<u8>, Vec<u8>> = 
        ImageBuffer::from_raw(self.width_px, self.height_px, bytes).expect("buffer length matches width * height * 4");
        img.save(path)
    }
}

#[derive(Debug, Clone)]
pub struct Camera {
    position:       Vec3,
    target:         Vec3,
    up:             Vec3,

    // Basis
    u:              Vec3,
    v:              Vec3,
    w:              Vec3,

    view_plane:     ViewPlane,
}

// Camera ~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

const MAX_DEPTH: u32 = 3;

/// How far to push a secondary ray off the surface it starts from, so it does
/// not re-hit that surface through rounding. f32 keeps about 7 digits, so the
/// error in a hit point grows with its distance from the origin; a fixed
/// offset that works at 50 units causes acne at a planetary 6000 km. Scales
/// with the point's magnitude and never drops below the small-scene value.
fn surface_bias(p: Vec3) -> f32 {
    (p.abs().max_element() * 1e-5).max(1e-3)
}

impl Camera {
    pub fn new(width_px: u32, height_px: u32, fov_deg: f32, position: Vec3, target: Vec3, up: Vec3) -> Self {
        let w: Vec3 = (position - target).normalize();
        let u: Vec3 = up.cross(w).normalize();
        let v: Vec3 = w.cross(u);

        Self {
            position,
            target,
            up,
            // Basis
            u,
            v,
            w,
            view_plane: ViewPlane::new(width_px, height_px, fov_deg),
        }
    }

    pub fn look_at(&mut self, position: Vec3, target: Vec3) {
        self.position = position;
        self.target = target;

        self.w = (position - target).normalize();
        self.u = self.up.cross(self.w).normalize();
        self.v = self.w.cross(self.u);
    }

    pub fn ray_for_pixel(&self, x: u32, y: u32) -> Ray {
        let vp = &self.view_plane;

        let plane_h = 2.0 * (vp.fov_rad() / 2.0).tan();
        let plane_w = plane_h * vp.aspect_ratio();

        // Pixel Center -> normalized plane coordinates (s, t)
        let s = (x as f32 + 0.5) / vp.width_px as f32;
        let t = 1.0 - (y as f32 + 0.5) / vp.height_px as f32;

        // Direction to the pixel on a view plane one unit in front of the eye.
        // Built from the camera basis alone: adding the eye position first and
        // subtracting it again loses the offsets when the camera is far from
        // the origin (f32 spacing is 16 km at the sun's distance).
        let dir = self.u * ((s - 0.5) * plane_w) + self.v * ((t - 0.5) * plane_h) - self.w;
        Ray::new(self.position, dir.normalize())
    }

    // pub fn shade(&self, hit: &Hit) -> RGBA {
    //     let c = (hit.normal + Vec3::ONE) * 0.5;
    //     RGBA::new(c.x, c.y, c.z, 1.0)
    // }

    fn shade(&self, ray: Ray, hit: &Hit, scene: &Scene) -> RGBA {
        let n = hit.normal;
        let v = -ray.direction();
        let mat = hit.material;
        // Texture map at the hit point using the UV coordinates
        let k_d = mat.k_d.sample(hit.uv);

        let mut color = mat.k_e.sample(hit.uv) * mat.emission_strength + k_d * scene.ambient;

        for light in &scene.lights {
            let to_light = light.position - hit.point;
            let l = to_light.normalize();
            let shadow_ray = Ray::new(hit.point + n * surface_bias(hit.point), l);

            let blocked = scene.hit(&shadow_ray, 0.001, to_light.length())
                .is_some_and(|h| !h.material.is_emissive());
            
            if blocked {
                continue;
            }

            let n_dot_l = n.dot(l).max(0.0);

            if n_dot_l <= 0.0 {
                continue
            }

            let h = (l + v).normalize();
            let n_dot_h = n.dot(h).max(0.0);

            color = color + k_d * light.intensity * n_dot_l;
            color = color + mat.k_s * light.intensity * n_dot_h.powf(mat.p);
        }

        color
    }

    fn trace(&self, ray: Ray, scene: &Scene, depth: u32) -> RGBA {
        let hit = scene.hit(&ray, 0.001, f32::MAX);

        // Radiance arriving from the far end of the ray, and how far away it is.
        let (mut color, t_hit) = match &hit {
            None => (scene.background.sample(sphere_uv(ray.direction())), f32::INFINITY),
            Some(h) => (self.shade(ray, h, scene), h.t),
        };

        if let Some(h) = &hit {
            let k_m = h.material.k_m;
            if depth > 0 && (k_m.r > 0.0 || k_m.g > 0.0 || k_m.b > 0.0) {
                let origin = h.point + h.normal * surface_bias(h.point);
                let reflected = Ray::new(origin, ray.direction().reflect(h.normal));
                color = color + k_m * self.trace(reflected, scene, depth - 1);
            }
        }

        // Any atmosphere the ray passed through attenuates what it saw and
        // adds its own glow: L = T * L_surface + L_in.
        for obj in &scene.objects {
            if let Some((atmo, center, r_planet)) = obj.atmosphere() {
                let (l_in, t) = atmo.march(&ray, t_hit, center, r_planet, &scene.lights);
                color = color * RGBA::new(t.x, t.y, t.z, 1.0)
                      + RGBA::new(l_in.x, l_in.y, l_in.z, 1.0);
            }
        }

        color
    }

    fn tonemap(c: RGBA, exposure: f32) -> RGBA {
        let f = |x: f32| 1.0 - (-exposure * x).exp();
        RGBA::new(f(c.r), f(c.g), f(c.b), 1.0)
    }

    pub fn render(&mut self, scene: &Scene) {
        let mut buffer = std::mem::take(&mut self.view_plane.buffer);

        buffer
        .par_chunks_mut(self.view_plane.width_px as usize)
        .enumerate()
        .for_each(|(y, row)| {
            for (x, px) in row.iter_mut().enumerate() {
                let ray = self.ray_for_pixel( x as u32, y as u32);
                let mut color = self.trace(ray, scene, MAX_DEPTH);
                if let Some(e) = scene.exposure {
                    color = Self::tonemap(color, e);
                }
                *px = color;
            }
        });

        self.view_plane.buffer = buffer;
    }

    pub fn save_png(&self, path: &str) -> image::ImageResult<()> {
        self.view_plane.save_png(path)
    }

    pub fn to_u32_buffer(&self) -> Vec<u32> {
        self.view_plane.buffer.par_iter().map(|px| {
            let [r, g, b, _] = px.to_bytes();
            (r as u32) << 16 | (g as u32) << 8 | (b as u32)
        }).collect()
    }
}
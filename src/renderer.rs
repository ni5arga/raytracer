use crate::ray::Ray;
use crate::hittable::Hittable;
use crate::vec3::{Color, Vec3, clamp};

pub fn ray_color<R: rand::Rng + ?Sized>(r: &Ray, world: &dyn Hittable, depth: u32, rng: &mut R) -> Color {
    if depth == 0 { return Color::new(0.0,0.0,0.0); }
    if let Some(rec) = world.hit(r, 0.001, f64::INFINITY) {
        let target = rec.p + rec.normal + Vec3::random_in_unit_sphere(rng);
        let scattered = Ray::new(rec.p, target - rec.p);
        return ray_color(&scattered, world, depth-1, rng) * 0.5;
    }
    let unit_direction = Vec3::unit_vector(r.direction);
    let t = 0.5*(unit_direction.y + 1.0);
    Color::new(1.0,1.0,1.0)*(1.0-t) + Color::new(0.5,0.7,1.0)*t
}

use std::io::{self, Write};

pub fn write_color(mut out: &mut dyn Write, pixel_color: Color, samples_per_pixel: u32) -> io::Result<()> {
    let mut r = pixel_color.x;
    let mut g = pixel_color.y;
    let mut b = pixel_color.z;

    let scale = 1.0 / (samples_per_pixel as f64);
    r = (r*scale).sqrt();
    g = (g*scale).sqrt();
    b = (b*scale).sqrt();

    let ir = (256.0 * clamp(r, 0.0, 0.999)) as u32;
    let ig = (256.0 * clamp(g, 0.0, 0.999)) as u32;
    let ib = (256.0 * clamp(b, 0.0, 0.999)) as u32;

    writeln!(out, "{} {} {}", ir, ig, ib)
}

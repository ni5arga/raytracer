pub mod vec3;
pub mod ray;
pub mod hittable;
pub mod sphere;
pub mod hittable_list;
pub mod camera;
pub mod renderer;

use std::io;
use std::io::Write;
use rand::Rng;

pub fn run() -> io::Result<()> {
    // image
    let aspect_ratio = 16.0 / 9.0;
    let image_width = 400usize;
    let image_height = ((image_width as f64) / aspect_ratio) as usize;
    let samples_per_pixel = 100u32;
    let max_depth = 50u32;

    // world
    let mut world = hittable_list::HittableList::new();
    world.add(Box::new(sphere::Sphere::new(vec3::Point3::new(0.0, -100.5, -1.0), 100.0)));
    world.add(Box::new(sphere::Sphere::new(vec3::Point3::new(0.0, 0.0, -1.0), 0.5)));
    world.add(Box::new(sphere::Sphere::new(vec3::Point3::new(-1.0, 0.0, -1.0), 0.5)));
    world.add(Box::new(sphere::Sphere::new(vec3::Point3::new(1.0, 0.0, -1.0), 0.5)));

    // camera
    let cam = camera::Camera::new();

    // output header
    let mut stdout = std::io::BufWriter::new(std::io::stdout());
    writeln!(stdout, "P3")?;
    writeln!(stdout, "{} {}", image_width, image_height)?;
    writeln!(stdout, "255")?;

    let mut rng = rand::thread_rng();

    for j in (0..image_height).rev() {
        eprintln!("scanlines remaining: {}", j);
        for i in 0..image_width {
            let mut pixel_color = vec3::Color::new(0.0, 0.0, 0.0);
            for _s in 0..samples_per_pixel {
                let u = (i as f64 + rng.gen::<f64>()) / (image_width as f64 - 1.0);
                let v = (j as f64 + rng.gen::<f64>()) / (image_height as f64 - 1.0);
                let r = cam.get_ray(u, v);
                pixel_color = pixel_color + renderer::ray_color(&r, &world, max_depth, &mut rng);
            }
            renderer::write_color(&mut stdout, pixel_color, samples_per_pixel)?;
        }
    }

    Ok(())
}

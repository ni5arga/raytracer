use crate::vec3::{Point3, Vec3};
use crate::hittable::{HitRecord, Hittable};
use crate::ray::Ray;

pub struct Sphere { pub center: Point3, pub radius: f64 }

impl Sphere { pub fn new(center: Point3, radius: f64) -> Self { Self { center, radius } } }

impl Hittable for Sphere {
    fn hit(&self, r: &Ray, t_min: f64, t_max: f64) -> Option<HitRecord> {
        let oc = r.origin - self.center;
        let a = r.direction.squared_length();
        let half_b = Vec3::dot(oc, r.direction);
        let c = oc.squared_length() - self.radius*self.radius;
        let discriminant = half_b*half_b - a*c;
        if discriminant < 0.0 { return None; }
        let sqrtd = discriminant.sqrt();

        let mut root = (-half_b - sqrtd)/a;
        if root < t_min || root > t_max {
            root = (-half_b + sqrtd)/a;
            if root < t_min || root > t_max { return None; }
        }

        let mut rec = HitRecord { t: root, p: r.at(root), normal: Vec3::new(0.0,0.0,0.0), front_face: true };
        let outward_normal = (rec.p - self.center) / self.radius;
        rec.set_face_normal(r, outward_normal);
        Some(rec)
    }
}

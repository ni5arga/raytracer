use crate::hittable::{Hittable, HitRecord};

pub struct HittableList { pub objects: Vec<Box<dyn Hittable>> }

impl HittableList {
    pub fn new() -> Self { Self { objects: vec![] } }
    pub fn add(&mut self, obj: Box<dyn Hittable>) { self.objects.push(obj); }
}

impl Hittable for HittableList {
    fn hit(&self, r: &crate::ray::Ray, t_min: f64, t_max: f64) -> Option<HitRecord> {
        let mut closest_so_far = t_max;
        let mut hit_anything: Option<HitRecord> = None;

        for obj in &self.objects {
            if let Some(temp_rec) = obj.hit(r, t_min, closest_so_far) {
                closest_so_far = temp_rec.t;
                hit_anything = Some(temp_rec);
            }
        }
        hit_anything
    }
}

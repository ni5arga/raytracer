use std::ops::{Add, Div, Mul, Neg, Sub};

#[derive(Clone, Copy, Debug)]
pub struct Vec3 {
    pub x: f64,
    pub y: f64,
    pub z: f64,
}

impl Vec3 {
    pub fn new(x: f64, y: f64, z: f64) -> Self { Self { x, y, z } }
    pub fn length(&self) -> f64 { (self.x*self.x + self.y*self.y + self.z*self.z).sqrt() }
    pub fn squared_length(&self) -> f64 { self.x*self.x + self.y*self.y + self.z*self.z }
    pub fn dot(u: Vec3, v: Vec3) -> f64 { u.x*v.x + u.y*v.y + u.z*v.z }
    pub fn cross(u: Vec3, v: Vec3) -> Vec3 { Vec3::new(u.y*v.z - u.z*v.y, u.z*v.x - u.x*v.z, u.x*v.y - u.y*v.x) }
    pub fn unit_vector(v: Vec3) -> Vec3 { v / v.length() }
    pub fn random_in_unit_sphere<R: rand::Rng + ?Sized>(rng: &mut R) -> Vec3 {
        loop {
            let p = Vec3::new(rng.gen_range(-1.0..1.0), rng.gen_range(-1.0..1.0), rng.gen_range(-1.0..1.0));
            if p.squared_length() < 1.0 { return p; }
        }
    }
}

impl Add for Vec3 { type Output = Vec3; fn add(self, rhs: Vec3) -> Vec3 { Vec3::new(self.x+rhs.x, self.y+rhs.y, self.z+rhs.z) } }
impl Sub for Vec3 { type Output = Vec3; fn sub(self, rhs: Vec3) -> Vec3 { Vec3::new(self.x-rhs.x, self.y-rhs.y, self.z-rhs.z) } }
impl Mul<f64> for Vec3 { type Output = Vec3; fn mul(self, rhs: f64) -> Vec3 { Vec3::new(self.x*rhs, self.y*rhs, self.z*rhs) } }
impl Mul<Vec3> for Vec3 { type Output = Vec3; fn mul(self, rhs: Vec3) -> Vec3 { Vec3::new(self.x*rhs.x, self.y*rhs.y, self.z*rhs.z) } }
impl Div<f64> for Vec3 { type Output = Vec3; fn div(self, rhs: f64) -> Vec3 { self * (1.0/rhs) } }
impl Neg for Vec3 { type Output = Vec3; fn neg(self) -> Vec3 { Vec3::new(-self.x, -self.y, -self.z) } }

pub type Point3 = Vec3;
pub type Color = Vec3;

pub fn clamp(x: f64, min: f64, max: f64) -> f64 {
    if x < min { return min; }
    if x > max { return max; }
    x
}

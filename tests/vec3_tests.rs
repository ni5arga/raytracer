use raytracer::vec3::{Vec3, clamp};
use rand::thread_rng;

#[test]
fn test_length_and_squared_length() {
    let v = Vec3::new(2.0, 3.0, 6.0);
    assert_eq!(v.squared_length(), 4.0 + 9.0 + 36.0);
    let len = v.length();
    assert!((len - (49.0f64).sqrt()).abs() < 1e-12);
}

#[test]
fn test_dot_and_cross() {
    let a = Vec3::new(1.0, 2.0, 3.0);
    let b = Vec3::new(4.0, -5.0, 6.0);
    let dot = Vec3::dot(a, b);
    assert_eq!(dot, 1.0*4.0 + 2.0*(-5.0) + 3.0*6.0);

    let cross = Vec3::cross(a, b);
    assert!((cross.x - 27.0).abs() < 1e-12);
    assert!((cross.y - 6.0).abs() < 1e-12);
    assert!((cross.z + 13.0).abs() < 1e-12);
}

#[test]
fn test_unit_vector() {
    let v = Vec3::new(0.0, 3.0, 4.0);
    let u = Vec3::unit_vector(v);
    assert!((u.length() - 1.0).abs() < 1e-12);
}

#[test]
fn test_random_in_unit_sphere() {
    let mut rng = thread_rng();
    for _ in 0..500 {
        let p = Vec3::random_in_unit_sphere(&mut rng);
        assert!(p.squared_length() < 1.0);
    }
}

#[test]
fn test_clamp() {
    assert_eq!(clamp(-1.0, 0.0, 1.0), 0.0);
    assert_eq!(clamp(2.0, 0.0, 1.0), 1.0);
    assert_eq!(clamp(0.5, 0.0, 1.0), 0.5);
}

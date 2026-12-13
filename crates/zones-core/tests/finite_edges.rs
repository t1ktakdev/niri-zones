use zones_core::{GeometryError, Rect};

#[test]
fn computed_edges_must_be_finite() {
    assert_eq!(Rect::new(f64::MAX, 0.0, f64::MAX, 1.0), Err(GeometryError::NonFinite));
    assert_eq!(Rect::new(0.0, f64::MAX, 1.0, f64::MAX), Err(GeometryError::NonFinite));
    assert!(Rect::new(-1920.0, -1080.0, 1920.0, 1080.0).is_ok());
}

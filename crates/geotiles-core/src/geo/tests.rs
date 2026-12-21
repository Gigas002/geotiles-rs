use super::*;

#[test]
fn affine_rejects_rotation_and_south_up() {
    assert!(GeoTransform::from_affine([0.0, 1.0, 0.1, 0.0, 0.0, -1.0]).is_err());
    assert!(GeoTransform::from_affine([0.0, 1.0, 0.0, 0.0, 0.0, 1.0]).is_err());
    assert!(GeoTransform::from_affine([0.0, 0.0, 0.0, 0.0, 0.0, -1.0]).is_err());
    assert!(GeoTransform::from_affine([f64::NAN, 1.0, 0.0, 0.0, 0.0, -1.0]).is_err());
}

#[test]
fn bounds_and_pixel_roundtrip() {
    let gt = GeoTransform::new(10.0, 50.0, 0.5, -0.25).unwrap();
    let b = gt.bounds(4, 8);
    assert_eq!(
        b,
        Bounds {
            min_x: 10.0,
            min_y: 48.0,
            max_x: 12.0,
            max_y: 50.0
        }
    );
    assert_eq!(gt.to_pixel(11.0, 49.0), (2.0, 4.0));
}

#[test]
fn intersection_requires_positive_area() {
    let a = Bounds {
        min_x: 0.0,
        min_y: 0.0,
        max_x: 1.0,
        max_y: 1.0,
    };
    let touching = Bounds {
        min_x: 1.0,
        min_y: 0.0,
        max_x: 2.0,
        max_y: 1.0,
    };
    assert!(a.intersection(&touching).is_none());
    let inner = Bounds {
        min_x: 0.5,
        min_y: -1.0,
        max_x: 3.0,
        max_y: 0.5,
    };
    let i = a.intersection(&inner).unwrap();
    assert_eq!((i.min_x, i.min_y, i.max_x, i.max_y), (0.5, 0.0, 1.0, 0.5));
}

#[test]
fn epsg_aliases() {
    assert_eq!(Crs::from_epsg(4326), Some(Crs::Wgs84));
    assert_eq!(Crs::from_epsg(3785), Some(Crs::WebMercator));
    assert_eq!(Crs::from_epsg(3395), None);
}

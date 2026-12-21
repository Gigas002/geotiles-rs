use super::*;

fn info(w: usize, h: usize, bands: usize) -> RasterInfo {
    RasterInfo {
        width: w,
        height: h,
        bands,
        transform: GeoTransform::new(0.0, 0.0, 1.0, -1.0).unwrap(),
        epsg: None,
    }
}

#[test]
fn memory_raster_reads_clamped_rows() {
    let mut r = MemoryRaster::new(info(2, 3, 1), (0..6).collect()).unwrap();
    let b = r.read_rows(1, 10).unwrap();
    assert_eq!((b.row_start, b.rows, b.data), (1, 2, vec![2, 3, 4, 5]));
    assert_eq!(r.read_rows(5, 1).unwrap().rows, 0);
}

#[test]
fn memory_raster_validates() {
    assert!(MemoryRaster::new(info(2, 2, 1), vec![0; 3]).is_err());
    assert!(MemoryRaster::new(info(2, 2, 5), vec![0; 20]).is_err());
    assert!(MemoryRaster::new(info(0, 2, 1), vec![]).is_err());
}

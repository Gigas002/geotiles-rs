use super::*;

#[test]
fn xyz_and_tms_paths() {
    let t = Tile::new(3, 1, 2);
    assert_eq!(
        DirSink::new("/o", false).tile_path(t, Format::Png),
        PathBuf::from("/o/2/3/1.png")
    );
    assert_eq!(
        DirSink::new("/o", true).tile_path(t, Format::Jpeg),
        PathBuf::from("/o/2/3/2.jpg")
    );
}

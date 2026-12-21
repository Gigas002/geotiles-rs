use super::*;

fn px(data: Vec<u8>, bands: usize) -> TilePixels {
    TilePixels { data, bands }
}

#[test]
fn synthesised_alpha_follows_dst() {
    // 2×2 RGB tile, real data only in the top-left pixel.
    let data = vec![10, 20, 30, 0, 0, 0, 0, 0, 0, 0, 0, 0];
    let dst = DstRect {
        x: 0,
        y: 0,
        width: 1,
        height: 1,
    };
    assert_eq!(
        convert_bands(px(data, 3), 4, 2, dst),
        vec![10, 20, 30, 255, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]
    );
}

#[test]
fn gray_replicates_and_color_reduces_to_luma() {
    let full = DstRect::full(1);
    assert_eq!(convert_bands(px(vec![7], 1), 3, 1, full), vec![7, 7, 7]);
    assert_eq!(
        convert_bands(px(vec![7, 9], 2), 4, 1, full),
        vec![7, 7, 7, 9]
    );
    assert_eq!(
        convert_bands(px(vec![255, 0, 0, 40], 4), 2, 1, full),
        vec![76, 40]
    );
    assert_eq!(
        convert_bands(px(vec![1, 2, 3, 4], 4), 3, 1, full),
        vec![1, 2, 3]
    );
    assert_eq!(
        convert_bands(px(vec![9, 8, 7], 3), 3, 1, full),
        vec![9, 8, 7]
    );
}

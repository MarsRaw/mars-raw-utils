use anyhow::Result;
use mru::m20::assemble::{
    FRAME_MATCH_PAIRS_SCALEFACTOR_1, FRAME_MATCH_PAIRS_SCALEFACTOR_2, NavcamTile,
};
use mru::m20::ncamlevels;
use mru::m20::ncamlevels::BufferGetBorderOverLap;
use mru::marsimage::MarsImage;
use mru::metadata::Subframe;

fn load_test_image_navright_sf_2() -> Result<MarsImage> {
    let raw = MarsImage::open(
        "tests/testdata/NRF_0731_0731848568_991ECM_N0361610NCAM12731_04_195J01.png",
    )?;
    let expected_width = 1288;
    let expected_height = 968;
    assert_eq!(raw.image.height, expected_height);
    assert_eq!(raw.image.width, expected_width);
    Ok(raw)
}

fn load_test_image_navright_sf_1() -> Result<MarsImage> {
    let raw = MarsImage::open(
        "tests/testdata/NLF_0670_0726421423_362ECM_N0320604NCAM08111_01_095J01.png",
    )?;
    let expected_width = 1288;
    let expected_height = 968;
    assert_eq!(raw.image.height, expected_height);
    assert_eq!(raw.image.width, expected_width);
    Ok(raw)
}

#[test]
fn test_load_image_sf_2() {
    let _ = load_test_image_navright_sf_2();
}

#[test]
fn test_load_image_sf_1() {
    let _ = load_test_image_navright_sf_1();
}

#[test]
fn test_get_buffer_border_overlap() {
    let raw = load_test_image_navright_sf_2().expect("Error loading image navright_sf_2");

    let top = raw
        .image
        .get_band(0)
        .get_top()
        .expect("Error extracting top subframe");

    let bottom = raw
        .image
        .get_band(0)
        .get_bottom()
        .expect("Error extracting bottom subframe");
    let left = raw
        .image
        .get_band(0)
        .get_left()
        .expect("Error extracting left subframe");
    let right = raw
        .image
        .get_band(0)
        .get_right()
        .expect("Error extracting right subframe");

    assert_eq!(top.width, raw.image.width - 4);
    assert_eq!(top.height, 12);

    assert_eq!(bottom.width, raw.image.width - 4);
    assert_eq!(bottom.height, 12);

    assert_eq!(left.width, 12);
    assert_eq!(left.height, raw.image.height - 4);

    assert_eq!(right.width, 12);
    assert_eq!(right.height, raw.image.height - 4);
}

#[test]
fn test_get_rgbimage_border_overlap() {
    let raw = load_test_image_navright_sf_2().expect("Failed to load test image navright_sf_2");

    let top = raw.image.get_top().expect("Error extracting top subframe");

    let bottom = raw
        .image
        .get_bottom()
        .expect("Error extracting bottom subframe");
    let left = raw
        .image
        .get_left()
        .expect("Error extracting left subframe");
    let right = raw
        .image
        .get_right()
        .expect("Error extracting right subframe");

    assert_eq!(top.width, raw.image.width - 4);
    assert_eq!(top.height, 12);
    assert_eq!(top.num_bands(), 3);

    assert_eq!(bottom.width, raw.image.width - 4);
    assert_eq!(bottom.height, 12);
    assert_eq!(bottom.num_bands(), 3);

    assert_eq!(left.width, 12);
    assert_eq!(left.height, raw.image.height - 4);
    assert_eq!(left.num_bands(), 3);

    assert_eq!(right.width, 12);
    assert_eq!(right.height, raw.image.height - 4);
    assert_eq!(right.num_bands(), 3);
}

#[test]
fn test_tile_id_determination_scale_factor_2() {
    let raw = load_test_image_navright_sf_2().expect("Failed to load test image navright_sf_2");
    let tile = NavcamTile::new_with_image(&raw);
    assert_eq!(
        tile.get_subframe_region(),
        Some(Subframe {
            start_sample: 2545,
            start_line: 1,
            width: 2576,
            height: 1936
        })
    );
    assert_eq!(tile.get_tile_id().unwrap(), 4);
    assert_eq!(tile.get_tile_id_scale_factor_2().unwrap(), 4);
    assert_eq!(tile.get_scale_factor(), 2);
}

#[test]
fn test_tile_id_determination_scale_factor_1() {
    let raw = load_test_image_navright_sf_1().expect("Failed to open test image navright_sf_1");
    let tile = NavcamTile::new_with_image(&raw);
    assert_eq!(
        tile.get_subframe_region(),
        Some(Subframe {
            start_sample: 1,
            start_line: 1,
            width: 1288,
            height: 968
        })
    );
    assert_eq!(tile.get_tile_id().unwrap(), 1);
    assert_eq!(tile.get_tile_id_scale_factor_1().unwrap(), 1);
    assert_eq!(tile.get_scale_factor(), 1);
}

#[test]
#[should_panic]
fn test_tile_id_determination_wrong_scale_factor_1() {
    let raw = load_test_image_navright_sf_2().expect("Failed to open test image navright_sf_2");
    let tile = NavcamTile::new_with_image(&raw);
    let _ = tile.get_tile_id_scale_factor_1();
}

#[test]
#[should_panic]
fn test_tile_id_determination_wrong_scale_factor_2() {
    let raw = load_test_image_navright_sf_1().expect("Failed to open test image navright_sf_1");
    let tile = NavcamTile::new_with_image(&raw);
    let _ = tile.get_tile_id_scale_factor_2();
}

#[test]
fn test_get_subframes_for_tile_id_pairs_scale_factor_2() {
    let image1 = load_test_image_navright_sf_2().expect("Failed to open test image navright_sf_2");
    let image2 = load_test_image_navright_sf_2().expect("Failed to open test image navright_sf_2");

    FRAME_MATCH_PAIRS_SCALEFACTOR_2.iter().for_each(|pair| {
        let _ = ncamlevels::get_subframes_for_tile_id_pair(
            &image1.image,
            &image2.image,
            pair[0],
            pair[1],
            2,
        );
    });
}

#[test]
fn test_get_subframes_for_tile_id_pairs_scale_factor_1() {
    let image1 = load_test_image_navright_sf_1().expect("Failed to open test image navright_sf_1");
    let image2 = load_test_image_navright_sf_1().expect("Failed to open test image navright_sf_1");

    FRAME_MATCH_PAIRS_SCALEFACTOR_1.iter().for_each(|pair| {
        let _ = ncamlevels::get_subframes_for_tile_id_pair(
            &image1.image,
            &image2.image,
            pair[0],
            pair[1],
            1,
        );
    });
}

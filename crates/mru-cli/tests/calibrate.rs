mod common;
use common::test_calibrate_with_file;
use common::test_calibrate_with_file_and_profile;

#[test]
fn calibrate_msl_mastcam_1() {
    test_calibrate_with_file_and_profile(
        "tests/testdata/msl-raw/5094ML1103620011207933C00_DXXX.jpg",
        "msl_mcam_rad",
        "tests/testdata/msl-raw/5094ML1103620011207933C00_DXXX-rjcal-rad.tif",
        "tests/testdata/msl-raw/5094ML1103620011207933C00_DXXX-rjcal-rad-metadata.json",
        true,
    );
}

#[test]
fn calibrate_msl_mastcam_2() {
    test_calibrate_with_file_and_profile(
        "tests/testdata/msl-raw/5094ML1103640071207957C00_DXXX.jpg",
        "msl_mcam_rad",
        "tests/testdata/msl-raw/5094ML1103640071207957C00_DXXX-rjcal-rad.tif",
        "tests/testdata/msl-raw/5094ML1103640071207957C00_DXXX-rjcal-rad-metadata.json",
        true,
    );
}

#[test]
fn calibrate_msl_navcam() {
    test_calibrate_with_file(
        "tests/testdata/msl-raw/NLB_850247516EDR_F1270990NCAM00385M_.JPG",
        "tests/testdata/msl-raw/NLB_850247516EDR_F1270990NCAM00385M_-rjcal.tif",
        "tests/testdata/msl-raw/NLB_850247516EDR_F1270990NCAM00385M_-rjcal-metadata.json",
        true,
    );
}

#[test]
fn calibrate_msl_mahli() {
    test_calibrate_with_file_and_profile(
        "tests/testdata/msl-raw/5101MH0003900011900472C00_DXXX.jpg",
        "msl_mahli_rad",
        "tests/testdata/msl-raw/5101MH0003900011900472C00_DXXX-rjcal-rad.tif",
        "tests/testdata/msl-raw/5101MH0003900011900472C00_DXXX-rjcal-rad-metadata.json",
        true,
    );
}

#[test]
fn calibrate_msl_chemcam() {
    test_calibrate_with_file(
        "tests/testdata/msl-raw/CR0_850237731EDR_F1270726CCAM04099M_.JPG",
        "tests/testdata/msl-raw/CR0_850237731EDR_F1270726CCAM04099M_-rjcal.tif",
        "tests/testdata/msl-raw/CR0_850237731EDR_F1270726CCAM04099M_-rjcal-metadata.json",
        true,
    );
}

#[test]
fn calibrate_msl_mardi() {
    test_calibrate_with_file(
        "tests/testdata/msl-raw/5100MD0018270000402187E01_DXXX.jpg",
        "tests/testdata/msl-raw/5100MD0018270000402187E01_DXXX-rjcal.tif",
        "tests/testdata/msl-raw/5100MD0018270000402187E01_DXXX-rjcal-metadata.json",
        true,
    );
}

#[test]
fn calibrate_psyche_a() {
    test_calibrate_with_file(
        "tests/testdata/psyche-raw/PSY_832239990-01_A_INFRARED_3.png",
        "tests/testdata/psyche-raw/PSY_832239990-01_A_INFRARED_3-rjcal.tif",
        "tests/testdata/psyche-raw/PSY_832239990-01_A_INFRARED_3-rjcal-metadata.json",
        true,
    );
}

#[test]
fn calibrate_psyche_b() {
    test_calibrate_with_file(
        "tests/testdata/psyche-raw/PSY_833397591-02_B_CLEAR.png",
        "tests/testdata/psyche-raw/PSY_833397591-02_B_CLEAR-rjcal.tif",
        "tests/testdata/psyche-raw/PSY_833397591-02_B_CLEAR-rjcal-metadata.json",
        true,
    );
}

#[test]
fn calibrate_m20_nav_assembled() {
    test_calibrate_with_file_and_profile(
        "tests/testdata/m20-raw/NLF_2022_0846447722_224ECM_N0930000NCAM03022_00_190J01-assembled.tif",
        "m20_ncam_mcz",
        "tests/testdata/m20-raw/NLF_2022_0846447722_224ECM_N0930000NCAM03022_00_190J01-assembled-rjcal-mcz.tif",
        "tests/testdata/m20-raw/NLF_2022_0846447722_224ECM_N0930000NCAM03022_00_190J01-assembled-rjcal-mcz-metadata.json",
        true,
    );
}

#[test]
fn calibrate_m20_mcam() {
    test_calibrate_with_file_and_profile(
        "tests/testdata/m20-raw/ZL0_2024_0846621331_145ECM_N0930000ZCAM10058_1100LMJ01.png",
        "m20_zcam_rad",
        "tests/testdata/m20-raw/ZL0_2024_0846621331_145ECM_N0930000ZCAM10058_1100LMJ01-rjcal-rad.tif",
        "tests/testdata/m20-raw/ZL0_2024_0846621331_145ECM_N0930000ZCAM10058_1100LMJ01-rjcal-rad-metadata.json",
        true,
    );
}

#[test]
fn calibrate_m20_watson() {
    test_calibrate_with_file_and_profile(
        "tests/testdata/m20-raw/SI1_2008_0845210175_003ECM_N0911496SRLC02500_0000LMJ01.png",
        "m20_watson_rad",
        "tests/testdata/m20-raw/SI1_2008_0845210175_003ECM_N0911496SRLC02500_0000LMJ01-rjcal-rad.tif",
        "tests/testdata/m20-raw/SI1_2008_0845210175_003ECM_N0911496SRLC02500_0000LMJ01-rjcal-rad-metadata.json",
        true,
    );
}

#[test]
fn calibrate_m20_pixl() {
    test_calibrate_with_file(
        "tests/testdata/m20-raw/PCW_2067_0850417155_000ECM_N09302547815173172346075J01.png",
        "tests/testdata/m20-raw/PCW_2067_0850417155_000ECM_N09302547815173172346075J01-rjcal.tif",
        "tests/testdata/m20-raw/PCW_2067_0850417155_000ECM_N09302547815173172346075J01-rjcal-metadata.json",
        true,
    );
}

#[test]
fn calibrate_m20_heli_rte() {
    test_calibrate_with_file_and_profile(
        "tests/testdata/m20-raw/HSF_1069_0761836163_653ECM_N0720001HELI00000_000085J01.png",
        "m20_hrte_rad",
        "tests/testdata/m20-raw/HSF_1069_0761836163_653ECM_N0720001HELI00000_000085J01-rjcal-rad.tif",
        "tests/testdata/m20-raw/HSF_1069_0761836163_653ECM_N0720001HELI00000_000085J01-rjcal-rad-metadata.json",
        true,
    );
}

#[test]
fn calibrate_m20_heli_nav() {
    test_calibrate_with_file(
        "tests/testdata/m20-raw/HNM_1069_0761832305_510ECM_N0720001HELI00476_0000LUJ01.png",
        "tests/testdata/m20-raw/HNM_1069_0761832305_510ECM_N0720001HELI00476_0000LUJ01-rjcal.tif",
        "tests/testdata/m20-raw/HNM_1069_0761832305_510ECM_N0720001HELI00476_0000LUJ01-rjcal-metadata.json",
        true,
    );
}

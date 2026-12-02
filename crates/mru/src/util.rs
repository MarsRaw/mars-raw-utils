use anyhow::{Result, anyhow};
use sciimg::path;
use sciimg::path::PathToStringExt;
use sciimg::util as sciutil;
use serde::Serialize;
use std::fs::File;
use std::io::Write;
use std::path::Path;
use url::Host;
use url::Url;

#[macro_export]
macro_rules! f {
    ($($arg:tt)*) => {
        format!($($arg)*)
    };
}

#[macro_export]
macro_rules! t {
    ($s:expr) => {
        format!("{:?}", $s)
    };
}

pub fn string_is_valid_f64(s: &str) -> bool {
    sciutil::string_is_valid_f64(s)
}

pub fn string_is_valid_u64(s: &str) -> bool {
    sciutil::string_is_valid_num::<u64>(s)
}

pub fn string_is_valid_f32(s: &str) -> bool {
    sciutil::string_is_valid_f32(s)
}

pub fn string_is_valid_i32(s: &str) -> bool {
    sciutil::string_is_valid_i32(s)
}

pub fn string_is_valid_u16(s: &str) -> bool {
    sciutil::string_is_valid_u16(s)
}

pub fn filename_char_at_pos(filename: &str, pos: usize) -> char {
    sciutil::filename_char_at_pos(filename, pos)
}

/// Returns the maximum value from a list of values
#[macro_export]
macro_rules! max {
    ($x: expr) => ($x);
    ($x: expr, $($z: expr),+) => {{
        let y = max!($($z),*);
        if $x > y {
            $x
        } else {
            y
        }
    }}
}

/// Returns the minimum value from a list of values
#[macro_export]
macro_rules! min {
    ($x: expr) => ($x);
    ($x: expr, $($z: expr),+) => {{
        let y = min!($($z),*);
        if $x < y {
            $x
        } else {
            y
        }
    }}
}

pub fn stringvec(a: &str, b: &str) -> Vec<String> {
    vec![a.to_owned(), b.to_owned()]
}

pub fn stringvec_b(a: &str, b: String) -> Vec<String> {
    vec![a.to_owned(), b]
}

#[deprecated]
pub fn image_exists_on_filesystem(image_url: &str) -> bool {
    let bn = path::basename(image_url);
    path::file_exists(bn.as_str())
}

pub fn save_image_json<P: AsRef<Path>, T: Serialize>(
    image_url: P,
    item: &T,
    output_path: Option<&str>,
) -> Result<()> {
    let path = image_url.as_ref();
    let item_str = serde_json::to_string_pretty(item)?;

    let write_to = match output_path {
        Some(p) => {
            let bn = path.file_name().unwrap().to_string();
            format!("{}/{}", p, bn)
        }
        None => path.to_string(),
    };

    save_image_json_from_string(&write_to, &item_str)
}

pub fn save_image_json_from_string<P: AsRef<Path>>(image_path: P, item: &String) -> Result<()> {
    let out_file = replace_image_extension(image_path, "-metadata.json");

    let path = Path::new(out_file.as_str());
    info!("Writing metadata file to {}", path.to_str().unwrap());

    let mut file = File::create(path)?;
    file.write_all(item.as_bytes())?;
    Ok(())
}

pub fn append_file_name<P: AsRef<Path>>(input_file: P, append: &str) -> String {
    let path = input_file.as_ref();

    let stem = path.file_stem().and_then(|s| s.to_str()).unwrap_or("");
    let new_name = match path.extension().and_then(|e| e.to_str()) {
        Some(ext) => format!("{stem}{append}.{ext}"),
        None => format!("{stem}{append}"),
    };

    path.with_file_name(new_name).to_string_lossy().into_owned()
}

pub fn replace_extension<P: AsRef<Path>>(from_file: P, new_extension: &str) -> Result<String> {
    if let Some(new_filename) = from_file.as_ref().with_extension(new_extension).to_str() {
        Ok(new_filename.to_string())
    } else {
        Err(anyhow!("Unable to replace filename"))
    }
}

pub fn replace_image_extension<P: AsRef<Path>>(input_file: P, append: &str) -> String {
    let path = input_file.as_ref();
    let stem = path.file_stem().and_then(|s| s.to_str()).unwrap_or("");
    path.with_file_name(format!("{stem}{append}"))
        .to_string_lossy()
        .into_owned()
}

pub fn url_has_full_hostname(input: &str) -> bool {
    let parsed_url = match Url::parse(input) {
        Ok(url) => url,
        Err(_) => return false,
    };

    match parsed_url.host() {
        Some(Host::Domain(domain)) => !domain.is_empty() && domain.contains('.'),
        Some(Host::Ipv4(_)) | Some(Host::Ipv6(_)) => true, // Or false if you strictly require a DNS hostname rather than an IP
        None => false,
    }
}

#[test]
fn test_url_has_full_hostname() {
    assert!(url_has_full_hostname("https://foo.com/bar"));
    assert!(!url_has_full_hostname("/bar"));
}

#[test]
fn test_append_file_name() {
    assert_eq!(
        append_file_name("5089MR1103360012602732C00_DXXX.jpg", "-foo"),
        "5089MR1103360012602732C00_DXXX-foo.jpg"
    );

    assert_eq!(
        append_file_name("5089MR1103360012602732C00_DXXX-rjcal-rad.tif", "-foo",),
        "5089MR1103360012602732C00_DXXX-rjcal-rad-foo.tif"
    );

    assert_eq!(
        append_file_name(
            "/home/kgill/data/MSL/5089/MCAM/5089MR1103360012602732C00_DXXX.jpg",
            "-foo"
        ),
        "/home/kgill/data/MSL/5089/MCAM/5089MR1103360012602732C00_DXXX-foo.jpg"
    );

    assert_eq!(
        append_file_name(
            "/home/kgill/data/MSL/5089/MCAM/5089MR1103360012602732C00_DXXX-rjcal-rad.tif",
            "-foo",
        ),
        "/home/kgill/data/MSL/5089/MCAM/5089MR1103360012602732C00_DXXX-rjcal-rad-foo.tif"
    );
}

#[test]
fn test_replace_image_extension() {
    assert_eq!(
        replace_image_extension("5089MR1103360012602732C00_DXXX.jpg", "-metadata.json"),
        "5089MR1103360012602732C00_DXXX-metadata.json"
    );

    assert_eq!(
        replace_image_extension(
            "5089MR1103360012602732C00_DXXX-rjcal-rad.tif",
            "-metadata.json",
        ),
        "5089MR1103360012602732C00_DXXX-rjcal-rad-metadata.json"
    );

    assert_eq!(
        replace_image_extension(
            "/home/kgill/data/MSL/5089/MCAM/5089MR1103360012602732C00_DXXX.jpg",
            "-metadata.json"
        ),
        "/home/kgill/data/MSL/5089/MCAM/5089MR1103360012602732C00_DXXX-metadata.json"
    );

    assert_eq!(
        replace_image_extension(
            "/home/kgill/data/MSL/5089/MCAM/5089MR1103360012602732C00_DXXX-rjcal-rad.tif",
            "-metadata.json",
        ),
        "/home/kgill/data/MSL/5089/MCAM/5089MR1103360012602732C00_DXXX-rjcal-rad-metadata.json"
    );
}

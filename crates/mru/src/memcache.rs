use sciimg::image::Image;
use sciimg::imagebuffer::ImageBuffer;
use sciimg::path::PathToStringExt;
use std::collections::HashMap;
use std::fs;
use std::path::Path;
use std::sync::Arc;
use std::sync::Mutex;

use anyhow::Result;
use anyhow::anyhow;

lazy_static! {
    static ref IMAGE_CACHE: Arc<Mutex<ImageCache<Image>>> =
        Arc::new(Mutex::new(ImageCache::default()));
    static ref IMAGEBUFFER_CACHE: Arc<Mutex<ImageCache<ImageBuffer>>> =
        Arc::new(Mutex::new(ImageCache::default()));
    static ref TEXT_CACHE: Arc<Mutex<ImageCache<String>>> =
        Arc::new(Mutex::new(ImageCache::default()));
}

/// A *very simple* in-memory cache. Wrapped in a mutex for some semblance of thread
/// safety. Returns copies which causes some memcopy overhead.
struct ImageCache<T: Clone> {
    cache: HashMap<String, T>,
}

impl<T: Clone> ImageCache<T> {
    pub fn default() -> Self {
        ImageCache {
            cache: HashMap::new(),
        }
    }

    pub fn cache_has_file<P: AsRef<Path>>(&self, file_path: P) -> bool {
        self.cache.contains_key(&file_path.as_ref().to_string())
    }

    pub fn load_file<P: AsRef<Path>, F: Fn(&str) -> Result<T>>(
        &mut self,
        file_path: P,
        load_image_file: F,
    ) -> Result<T> {
        if self.cache_has_file(&file_path) {
            match self.cache.get(&file_path.as_ref().to_string()) {
                Some(img) => {
                    debug!("File found in cache: {:?}", file_path.as_ref());
                    Ok(img.clone())
                }
                None => Err(anyhow!("file not in cache")),
            }
        } else {
            let img_res = load_image_file(&file_path.as_ref().to_string());
            match img_res {
                Ok(img) => {
                    debug!("Adding file to calibration cache: {:?}", file_path.as_ref());
                    self.cache
                        .insert(file_path.as_ref().to_string(), img.clone());
                    debug!("File inserted into cache");
                    Ok(img)
                }
                Err(why) => panic!(
                    "Failed to load image from {:?}: {:?}",
                    file_path.as_ref(),
                    why
                ),
            }
        }
    }
}

pub fn load_image<P: AsRef<Path>>(file_path: P) -> Result<Image> {
    IMAGE_CACHE
        .lock()
        .unwrap()
        .load_file(file_path, |fp| Image::open_str(fp))
}

pub fn load_imagebuffer<P: AsRef<Path>>(file_path: P) -> Result<ImageBuffer> {
    IMAGEBUFFER_CACHE
        .lock()
        .unwrap()
        .load_file(file_path, |fp| ImageBuffer::from_file(fp))
}

pub fn load_text_file<P: AsRef<Path>>(file_path: P) -> Result<String> {
    TEXT_CACHE.lock().unwrap().load_file(file_path, |fp| {
        vprintln!("Loading text file from {}", fp);
        match fs::read_to_string(fp) {
            Ok(s) => {
                info!("File of {} length read successfully", s.len());
                Ok(s)
            }
            Err(why) => {
                error!("Error reading file: {:?}", why);
                Err(anyhow!(why))
            }
        }
    })
}

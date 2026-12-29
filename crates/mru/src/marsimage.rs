use std::{path::Path, str::FromStr};

use anyhow::{Error, Result, anyhow};
use sciimg::{
    DnVec, VecMath,
    camera::cahvore::Cahvore,
    debayer::DebayerMethod,
    drawable::Drawable,
    enums::ImageMode,
    image::{DownsampleImage, DownsampleScale, Image, ResizableImage, SaveImage},
    imagebuffer::ImageBuffer,
    inpaint,
    output::{self, OutputFormat},
    path::{self, PathToStringExt},
    resize::ResizeFilter,
};

use crate::{
    calibration::decompanding::LookUpTable,
    calibration::flatfield,
    calibration::inpaintmask,
    enums::{self, Instrument},
    metadata::{
        Metadata,
        MissionMetadata::{self, Surface},
        Subframe, load_image_metadata,
    },
    util,
};
use image::ImageReader;

impl Subframe {
    fn from_mars_image(img: &MarsImage) -> Self {
        Self {
            start_sample: 0,
            start_line: 0,
            width: img.image.width,
            height: img.image.height,
        }
    }
}

#[derive(Clone)]
pub struct MarsImage {
    pub image: Image,
    pub instrument: enums::Instrument,
    pub metadata: Metadata,
    empty: bool,
    pub file_path: Option<String>,
}

impl MarsImage {
    pub fn new(width: usize, height: usize, instrument: enums::Instrument) -> Self {
        MarsImage {
            image: Image::new_with_bands(width, height, 3, ImageMode::U8BIT).unwrap(),
            instrument,
            metadata: Metadata::default(),
            empty: false,
            file_path: None,
        }
    }

    pub fn from_image(img: &Image, instrument: enums::Instrument) -> Self {
        MarsImage {
            image: img.clone(),
            instrument,
            metadata: Metadata::default(),
            empty: false,
            file_path: None,
        }
    }

    pub fn new_emtpy() -> Self {
        MarsImage {
            image: Image::new_empty().unwrap(),
            instrument: enums::Instrument::None,
            metadata: Metadata::default(),
            empty: true,
            file_path: None,
        }
    }

    pub fn is_empty(&self) -> bool {
        self.empty
    }

    pub fn open<P: AsRef<Path>>(file_path: P) -> Result<Self> {
        if !path::file_exists(&file_path) {
            return Err(anyhow!("File not found: {:?}", file_path.as_ref()));
        }

        vprintln!("Loading image from {:?}", file_path.as_ref());

        let metadata = MarsImage::load_image_metadata(&file_path);

        let instrument_str = match &metadata.mission {
            MissionMetadata::Surface(surface_metadata) => surface_metadata.instrument.clone(),
            MissionMetadata::Flight(flight_metadata) => flight_metadata.instrument.clone(),
        };

        let instrument = match Instrument::from_str(&instrument_str) {
            Ok(instrument) => instrument,
            Err(_) => Instrument::None,
        };

        let image = match Image::open(&file_path) {
            Ok(image) => image,
            Err(why) => {
                return Err(anyhow!(
                    "Failed to open file {:?}: {:?}",
                    file_path.as_ref(),
                    why
                ));
            }
        };

        Ok(MarsImage {
            image,
            instrument,
            metadata,
            empty: false,
            file_path: Some(file_path.as_ref().to_string()),
        })
    }

    fn is_jpeg<P: AsRef<Path>>(file_path: P) -> Result<bool, Box<dyn std::error::Error>> {
        let reader = ImageReader::open(file_path)?.with_guessed_format()?;

        Ok(matches!(reader.format(), Some(image::ImageFormat::Jpeg)))
    }

    pub fn reload_with_dct_coefficient_fix(&mut self) -> Result<()> {
        let file_path = match &self.file_path {
            Some(fp) => fp,
            None => return Err(anyhow!("Cannot reload: not originally loaded from file")),
        };

        if !Self::is_jpeg(file_path).unwrap_or(false) {
            return Err(anyhow!("Image not a JPEG"));
        }

        self.image = match Image::open_bayer_jpeg(file_path, true) {
            Ok(image) => image,
            Err(why) => return Err(anyhow!("Failed to open file: {:?}", why)),
        };

        Ok(())
    }

    pub fn open_dct_coefficient_fix<P: AsRef<Path>>(file_path: P) -> Result<Self> {
        if !path::file_exists(&file_path) {
            return Err(anyhow!("File not found: {:?}", file_path.as_ref()));
        }

        // We can only use this method if the input file is a jpeg. We use the image create to determine
        // this. If it is a jpeg, great, otherwise fallback to the MarsImage::open function.
        if match Self::is_jpeg(&file_path) {
            Err(why) => panic!("Cannot determine image type: {:?}", why),
            Ok(d) => d,
        } {
            // Load the jpeg
            let metadata = MarsImage::load_image_metadata(&file_path);

            let instrument_str = match &metadata.mission {
                MissionMetadata::Surface(surface_metadata) => surface_metadata.instrument.clone(),
                MissionMetadata::Flight(flight_metadata) => flight_metadata.instrument.clone(),
            };

            let image = match Image::open_bayer_jpeg(&file_path, true) {
                Ok(image) => image,
                Err(why) => return Err(anyhow!("Failed to open file: {:?}", why)),
            };

            let instrument = match Instrument::from_str(&instrument_str) {
                Ok(instrument) => instrument,
                Err(_) => Instrument::None,
            };

            Ok(MarsImage {
                image,
                instrument,
                metadata: MarsImage::load_image_metadata(&file_path),
                empty: false,
                file_path: Some(file_path.as_ref().to_string()),
            })
        } else {
            // Otherwise fall back on the standard loading
            MarsImage::open(file_path)
        }
    }

    pub fn load_image_metadata<P: AsRef<Path>>(file_path: P) -> Metadata {
        let metadata_file = util::replace_image_extension(file_path, "-metadata.json");
        info!("Checking for metadata file at {}", metadata_file);
        if path::file_exists(metadata_file.as_str()) {
            info!("Metadata file exists for loaded image: {}", metadata_file);
            match load_image_metadata(&metadata_file) {
                Err(why) => panic!("couldn't open {}", why),
                Ok(md) => md,
            }
        } else {
            Metadata::default()
        }
    }

    pub fn apply_weight(&mut self, r_scalar: f32, g_scalar: f32, b_scalar: f32) {
        self.image.apply_weight_on_band(r_scalar, 0);
        self.image.apply_weight_on_band(g_scalar, 1);
        self.image.apply_weight_on_band(b_scalar, 2);
        self.metadata.processing.radiometric = true;
    }

    pub fn debayer(&mut self) {
        self.image.debayer();

        self.metadata.processing.debayer = true;
    }

    pub fn debayer_with_method(&mut self, method: DebayerMethod) {
        vprintln!("Debayering with method: {:?}", method);
        self.image.debayer_with_method(method);

        self.metadata.processing.debayer = true;
    }

    pub fn set_linearized(&mut self) {
        self.metadata.processing.linearized = true;
    }

    pub fn decompand(&mut self, ilt: &LookUpTable) {
        self.image.decompand(&ilt.to_array());
        self.metadata.processing.decompand = true;
    }

    pub fn compand(&mut self, ilt: &LookUpTable) {
        self.image.compand(&ilt.to_array());
        self.metadata.processing.decompand = false;
    }

    pub fn apply_flat(&mut self, flat: &Image) {
        self.image.apply_flat(flat);
        self.metadata.processing.flatfield = true;
    }

    pub fn flatfield_with_flat(&mut self, flat: &Image) {
        self.apply_flat(flat);
    }

    pub fn crop(&mut self, x: usize, y: usize, width: usize, height: usize) {
        self.image.crop(x, y, width, height);
        self.metadata.processing.cropped = true;
    }

    pub fn flatfield(&mut self) {
        let mut flat = if let Ok(flat) = flatfield::load_flat(self.instrument) {
            flat
        } else {
            warn!("No flat field found for instrument {:?}", self.instrument);
            return;
        };

        let subframe_opt = match &self.metadata.mission {
            MissionMetadata::Surface(md) => md.subframe_rect.clone(),
            MissionMetadata::Flight(md) => md.subframe_rect.clone(),
        };

        if let Some(sf) = subframe_opt {
            info!(
                "Cropping flat with x/y/width/height: {},{} {}x{}",
                sf.start_sample, sf.start_line, sf.width, sf.height
            );

            flat.image
                .crop(sf.start_sample - 1, sf.start_line - 1, sf.width, sf.height);
        }

        // If the flat is still too big we'll
        // crop the flatfield image if it's larger than the input image.
        // Sizes need to match
        if flat.image.width > self.image.width {
            let x = (flat.image.width - self.image.width) / 2;
            let y = (flat.image.height - self.image.height) / 2;
            info!(
                "Cropping flat with x/y/width/height: {},{} {}x{}",
                x, y, self.image.width, self.image.height
            );
            flat.image.crop(x, y, self.image.width, self.image.height);
        }

        // if inpaint::inpaint_supported_for_instrument(self.instrument) {
        //     flat.apply_inpaint_fix().unwrap();
        // } else {
        //     vprintln!("No inpaint available for flatfield image on {:?}", self.instrument);
        // }
        self.apply_flat(&flat.image);
    }

    pub fn apply_alpha(&mut self, mask: &ImageBuffer) {
        self.image.copy_alpha_from(mask);
    }

    pub fn clear_alpha(&mut self) {
        self.image.clear_alpha();
    }

    pub fn get_alpha_at(&self, x: usize, y: usize) -> bool {
        self.image.get_alpha_at(x, y)
    }

    pub fn apply_inpaint_fix(&mut self) -> Result<()> {
        let mask = inpaintmask::load_mask(self.instrument)?;
        self.apply_inpaint_fix_with_mask(&mask)
    }

    pub fn apply_inpaint_fix_with_mask(&mut self, mask: &ImageBuffer) -> Result<()> {
        let mut fixed = inpaint::apply_inpaint_to_buffer(&self.image, mask)?;
        fixed.set_mode(self.image.get_mode());
        self.image = fixed;

        self.metadata.processing.inpaint = true;
        Ok(())
    }

    pub fn hot_pixel_correction(&mut self, window_size: i32, threshold: f32) {
        self.image.hot_pixel_correction(window_size, threshold);
    }

    pub fn dark_signal_correction_with_ref_cols(&mut self, masked_col_index: usize) {
        self.image
            .dark_signal_correction_with_ref_cols(masked_col_index);
    }

    pub fn desmear_ccd_image(&mut self, epsilon: f32) {
        self.image.desmear_ccd_image(epsilon);
    }

    pub fn to_mono(&mut self) {
        self.image.to_mono();
    }

    /// Creates a grayscale copy
    pub fn to_grayscale(&self) -> Result<Self> {
        let mut new_mars_image = self.clone();
        new_mars_image.image = new_mars_image.image.to_grayscale()?;
        Ok(new_mars_image)
    }

    pub fn calc_histogram(&self, band: usize) -> DnVec {
        let buffer = self.image.get_band(band);
        let mut hist = DnVec::fill(255, 0.0);
        (0..buffer.buffer.len()).for_each(|i| {
            let r = self.image.get_band(0).buffer[i];
            let g = self.image.get_band(1).buffer[i];
            let b = self.image.get_band(2).buffer[i];
            hist[r as usize] += 1.0;
            hist[g as usize] += 1.0;
            hist[b as usize] += 1.0;
        });
        hist
    }

    fn is_index_a_histogram_gap(hist: &DnVec, index: usize) -> bool {
        // We will define a histogram gap as an index with a zero value that is bounded by
        // non-zero values.
        if index == 0 || index == 254 {
            // So by definition, the zeroth and last index cannot be a gap
            false
        } else {
            hist[index] == 0.0 && hist[index - 1] > 0.0 && hist[index + 1] > 0.0
        }
    }

    fn compute_destretch_lut(&self) -> DnVec {
        let hist = self.calc_histogram(0);
        let mut lut = DnVec::zeros(255);

        let mut value_minus = 0.0;
        (0..255).for_each(|i| {
            if MarsImage::is_index_a_histogram_gap(&hist, i) {
                value_minus += 1.0;
            }
            lut[i] = i as f32 - value_minus;
        });
        lut
    }

    fn destretch_buffer_with_lut(buffer: &ImageBuffer, lut: &DnVec) -> ImageBuffer {
        let mut corrected = buffer.clone();
        (0..corrected.buffer.len()).for_each(|i| {
            corrected.buffer[i] = lut[corrected.buffer[i].round() as usize];
        });
        corrected
    }

    pub fn destretch_image(&mut self) {
        let lut = self.compute_destretch_lut();
        (0..self.image.num_bands()).for_each(|i| {
            self.image.set_band(
                &MarsImage::destretch_buffer_with_lut(self.image.get_band(i), &lut),
                i,
            );
        });
    }

    pub fn get_subframe_region(&self) -> Subframe {
        self.metadata
            .as_surface()
            .map(|rover_metadata| match &rover_metadata.subframe_rect {
                Some(sr) => sr.to_owned(),
                None => Subframe::from_mars_image(self),
            })
            .unwrap()
    }

    pub fn get_scale_factor(&self) -> usize {
        match self.metadata.as_surface() {
            Some(sm) => sm.scale_factor as usize,
            None => 1,
        }
    }

    pub fn get_cahvor(&self) -> Option<Cahvore> {
        self.metadata
            .as_surface()
            .map(|rover_metadata| rover_metadata.camera_model_component_list.clone())
    }
}

impl DownsampleImage for MarsImage {
    fn downsample(&mut self, factor: DownsampleScale) -> Result<()> {
        self.downsample_with_filter(factor, ResizeFilter::Lanczos3)
    }

    // Downsample given a power-of-2 ratio
    fn downsample_with_filter(
        &mut self,
        factor: DownsampleScale,
        filter: ResizeFilter,
    ) -> Result<()> {
        self.image.downsample_with_filter(factor, filter)?;

        let mut md = match self.metadata.as_surface() {
            Some(md) => md.clone(),
            None => return Err(anyhow!("Invalid metadata attached to surface image")),
        };
        md.scale_factor *= factor.scalar() as u32;

        self.metadata.mission = Surface(md);

        Ok(())
    }
}

impl ResizableImage for MarsImage {
    fn resize_to(&mut self, to_width: usize, to_height: usize) -> Result<()> {
        self.resize_to_with_filter(to_width, to_height, ResizeFilter::Lanczos3)
    }

    // Resize image to an arbitrary size
    fn resize_to_with_filter(
        &mut self,
        to_width: usize,
        to_height: usize,
        filter: ResizeFilter,
    ) -> Result<()> {
        self.image
            .resize_to_with_filter(to_width, to_height, filter)
    }
}

impl SaveImage for MarsImage {
    fn save<P: AsRef<Path>>(&self, to_file: P) -> Result<()> {
        match output::get_default_output_format() {
            Ok(format) => self.save_with_format(to_file, format),
            Err(why) => Err(why),
        }
    }

    fn save_with_format<P: AsRef<Path>>(&self, to_file: P, format: OutputFormat) -> Result<()> {
        self.image.save_with_format(&to_file, format)?;
        info!("Writing image buffer to file at {:?}", to_file.as_ref());
        if path::parent_exists_and_writable(&to_file) {
            if self.metadata.processing.history.is_empty() {
                warn!("Saving MarsImage without history");
            }

            let mut md_to_save = self.metadata.clone();
            md_to_save.processing.update_history();

            util::save_image_json(to_file, &md_to_save, None)?;
            info!("File saved.");
            Ok(())
        } else {
            Err(Error::msg(format!(
                "Parent does not exist or cannot be written: {}",
                path::get_parent(to_file)
            )))
        }
    }
}

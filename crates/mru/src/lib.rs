#![cfg_attr(not(test), forbid(unsafe_code))]

extern crate clap;

#[macro_use]
extern crate lazy_static;

#[macro_use]
extern crate stump;

/// Routines for creating stereo anaglyph images
pub mod anaglyph;

/// Support for calibration file loading
pub mod calibfile;

/// Calibration entrypoint
pub mod calibrate;

/// Support for calibration specification profiles
pub mod calprofile;

/// Image linearization and mosaic compositing
pub mod composite;

/// Constant values
pub mod constants;

/// Pixel value decompanding/decompression
pub mod decompanding;

/// Image color channel decorrelation
pub mod decorr;

/// Processing for ENV sequence change detection/dust devils.
pub mod diffgif;

// /// Extensions for `RgbImage` to add basic 2d polygon rendering
// pub mod drawable;

/// Basic enumerations
pub mod enums;

/// Image flat field processing
pub mod flatfield;

/// Focus stack processing
pub mod focusmerge;

/// Remote data retrieval via HTTP
pub mod httpfetch;

/// Extensions to `RgbImage` to support Mars mission image data
pub mod marsimage;

/// Image inpainting
pub mod inpaintmask;

/// Instrument hash map
pub mod instrumentmap;

/// JSON API interactions
pub mod jsonfetch;

/// Routines for Mars2020 Perseverance/Ingenuity processing
pub mod m20;

/// Routines for Mars Exploration Rover Opportunity/Spirit processing
pub mod mer;

/// Base image metadata structures and parsing
pub mod metadata;

/// Routines for Mars Science Laboratory Curiosity Rover processing
pub mod msl;

/// Routines for InSight image processing
pub mod nsyt;

/// Routines for projecting look vectors to cylindrical, polar, etc
pub mod projection;

/// Routines and data structures for Psyche image processing
pub mod psyche;

/// Time and date support
pub mod time;

/// General utilities
#[macro_use]
pub mod util;

pub mod remotequery;

/// A simple file cache for calibration files that would otherwise need to be loaded repeatedly in batch operations.
pub mod memcache;

/// Procedures for working with calibration data
pub mod caldata;

/// Retrieval of orbiter overpasses
pub mod passes;

pub mod dsnevents;

pub mod dsnstatus;

pub mod location;

/// A collection of serde de/serializers for various types
pub mod serializers;

// Procedures for support stereo processing
pub mod stereo;

// Container for handling expected subframes
pub mod subframing;

// Linearize lens distortion based on CAHVORE camera model
pub mod linearize;

// Stereo range from a left/right pair of CAHVORE-modeled images.
pub mod range;

pub mod stereomesh;

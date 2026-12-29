#![cfg_attr(not(test), forbid(unsafe_code))]

extern crate clap;

#[macro_use]
extern crate lazy_static;

#[macro_use]
extern crate stump;

/// Routines for creating stereo anaglyph images
pub mod anaglyph;

/// Support for calibration activities
pub mod calibration;

/// Image linearization and mosaic compositing
pub mod composite;

/// Constant values
pub mod constants;

/// Image color channel decorrelation
pub mod decorr;

/// Processing for ENV sequence change detection/dust devils.
pub mod diffgif;

// /// Extensions for `RgbImage` to add basic 2d polygon rendering
// pub mod drawable;

/// Basic enumerations
pub mod enums;

/// Focus stack processing
pub mod focusmerge;

/// Extensions to `RgbImage` to support Mars mission image data
pub mod marsimage;

/// Instrument hash map
pub mod instrumentmap;

/// Support for HTTP-based requests
pub mod remote;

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

/// Retrieval of orbiter overpasses
pub mod dsn;

pub mod location;

/// A collection of serde de/serializers for various types
pub mod serializers;

// Container for handling expected subframes
pub mod subframing;

// Linearize lens distortion based on CAHVORE camera model
pub mod linearize;

// Stereo products from a left/right pair of CAHVORE-modeled images.
pub mod stereo;

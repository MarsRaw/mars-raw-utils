// Support for managing calibration data from remote repositories
pub mod caldata;

// Support for identifying and loading calibration files
pub mod calibfile;

// Calibration (such that it is) routines.
pub mod calibrate;

// Support for decompanding (look-up tables)
pub mod decompanding;

// Support for loading flat field files
pub mod flatfield;

// Support for loading inpaint mask files
pub mod inpaintmask;

// Support for per-instrument calibration profiles
pub mod profile;

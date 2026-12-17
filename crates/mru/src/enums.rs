use anyhow::{Result, anyhow};
use clap::ValueEnum;
use serde::{Deserialize, Serialize};
use std::str::FromStr;
use std::{fmt, num::ParseIntError};

// Supported missions
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
pub enum Mission {
    MSL, // Mars Science Laboratory - Curiosity Rover
    #[default]
    Mars2020, // Perseverance Rover
    InSight, // InSight Lander
    MerA, // Mars Exploration Rovers - Spirit Rover
    MerB, // Mars Exploration Rovers - Opportunity Rover
    Psyche, // Psyche mission to 16 Psyche
}

impl fmt::Display for Mission {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Mission::InSight => write!(f, "InSight"),
            Mission::Mars2020 => write!(f, "Mars2020"),
            Mission::MSL => write!(f, "Mars Science Laboratory"),
            Mission::MerA => write!(f, "Mars Exploration Rover A"),
            Mission::MerB => write!(f, "Mars Exploration Rover B"),
            Mission::Psyche => write!(f, "Psyche"),
        }
    }
}

/// Representation of left/right side of a stereo image with an option to simply not care (or unknown).
#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub enum Eye {
    Right,
    Left,
    DontCare,
}

// Supported instruments
#[derive(Debug, Copy, Clone, PartialEq, Eq, Default)]
pub enum Instrument {
    MslMAHLI,
    MslMastcamLeft,
    MslMastcamRight,
    MslNavCamRight, // Limiting to RCE-B camera for ECAM. For now.
    MslNavCamLeft,
    MslFrontHazLeft,
    MslFrontHazRight,
    MslRearHazLeft,
    MslRearHazRight,
    MslMARDI,
    MslChemCam,
    M20MastcamZLeft,
    M20MastcamZRight,
    M20NavcamLeft,
    M20NavcamRight,
    M20FrontHazLeft,
    M20FrontHazRight,
    M20RearHazLeft,
    M20RearHazRight,
    M20Watson,
    M20SuperCam,
    M20Pixl,
    M20SkyCam,
    M20HeliNav,
    M20HeliRte,
    M20SherlocAci,
    M20CacheCam,
    M20EdlRdcam,
    NsytICC,
    NsytIDC,
    PsycheCameraA,
    PsycheCameraB,
    #[default]
    None,
}

impl FromStr for Instrument {
    type Err = ParseIntError;

    fn from_str(s: &str) -> Result<Instrument, ParseIntError> {
        Ok(match s.to_uppercase().as_str() {
            "MCZ_LEFT" => Instrument::M20MastcamZLeft,
            "MCZ_RIGHT" => Instrument::M20MastcamZRight,
            "FRONT_HAZCAM_LEFT_A" | "FRONT_HAZCAM_LEFT_B" => Instrument::M20FrontHazLeft,
            "FRONT_HAZCAM_RIGHT_A" | "FRONT_HAZCAM_RIGHT_B" => Instrument::M20FrontHazRight,
            "REAR_HAZCAM_LEFT" => Instrument::M20RearHazLeft,
            "REAR_HAZCAM_RIGHT" => Instrument::M20RearHazRight,
            "NAVCAM_LEFT" => Instrument::M20NavcamLeft,
            "NAVCAM_RIGHT" => Instrument::M20NavcamRight,
            "SHERLOC_WATSON" => Instrument::M20Watson,
            "HELI_NAV" => Instrument::M20HeliNav,
            "HELI_RTE" => Instrument::M20HeliRte,
            "PIXL_MCC" => Instrument::M20Pixl,
            "SKYCAM" => Instrument::M20SkyCam,
            "SUPERCAM_RMI" => Instrument::M20SuperCam,
            "SHERLOC_ACI" => Instrument::M20SherlocAci,
            "CACHECAM" => Instrument::M20CacheCam,
            "EDL_RDCAM" => Instrument::M20EdlRdcam,
            "MAST_LEFT" => Instrument::MslMastcamLeft,
            "MAST_RIGHT" => Instrument::MslMastcamRight,
            "MAHLI" => Instrument::MslMAHLI,
            "MARDI" => Instrument::MslMARDI,
            "FHAZ_LEFT_A" | "FHAZ_LEFT_B" => Instrument::MslFrontHazLeft,
            "FHAZ_RIGHT_A" | "FHAZ_RIGHT_B" => Instrument::MslFrontHazRight,
            "RHAZ_LEFT_A" | "RHAZ_LEFT_B" => Instrument::MslRearHazLeft,
            "RHAZ_RIGHT_A" | "RHAZ_RIGHT_B" => Instrument::MslRearHazRight,
            "NAV_LEFT_A" | "NAV_LEFT_B" => Instrument::MslNavCamLeft,
            "NAV_RIGHT_A" | "NAV_RIGHT_B" => Instrument::MslNavCamRight,
            "CHEMCAM_RMI" => Instrument::MslChemCam,
            "A" | "PSYCHE_A" => Instrument::PsycheCameraA,
            "B" | "PSYCHE_B" => Instrument::PsycheCameraB,
            "IDC" => Instrument::NsytIDC,
            "ICC" => Instrument::NsytICC,
            _ => Instrument::None,
        })
    }
}

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub enum CalFileType {
    FlatField,
    InpaintMask,
    Mask,
    Lut,
}

#[derive(Debug, Copy, Clone, PartialEq, Eq, Serialize, Deserialize, Default, ValueEnum)]
pub enum Projection {
    #[default]
    Equirectangular,
    Perspective,
    EqualArea,
    Mercator,
    PolarEquidistant,
    PolarStereographic,
    PolarEqualArea,
    PolarOrthographic,
    PolarRectilinear,
}

impl Projection {
    pub fn is_cylindrical(&self) -> bool {
        matches!(
            self,
            Self::EqualArea | Self::Equirectangular | Self::Mercator | Self::Perspective
        )
    }

    pub fn is_polar(&self) -> bool {
        matches!(
            self,
            Self::PolarEqualArea
                | Self::PolarEquidistant
                | Self::PolarOrthographic
                | Self::PolarRectilinear
                | Self::PolarStereographic
        )
    }
}

#[derive(Debug, Copy, Clone, PartialEq, Eq, Serialize, Deserialize, Default, ValueEnum)]
pub enum VerticalPerspective {
    Sky,
    #[default]
    Ground,
    GroundAngle,
}

// Controlled image downscaling
#[derive(Debug, Copy, Clone, PartialEq, Eq, Default, ValueEnum)]
pub enum DownsampleScale {
    #[default]
    #[value(name = "1")]
    ScaleFactor1,

    #[value(name = "2")]
    ScaleFactor2,

    #[value(name = "4")]
    ScaleFactor4,

    #[value(name = "8")]
    ScaleFactor8,
}

impl DownsampleScale {
    pub fn scalar(&self) -> usize {
        match self {
            Self::ScaleFactor1 => 1,
            Self::ScaleFactor2 => 2,
            Self::ScaleFactor4 => 4,
            Self::ScaleFactor8 => 8,
        }
    }

    pub fn from_num(num: u32) -> Result<DownsampleScale> {
        match num {
            1 => Ok(DownsampleScale::ScaleFactor1),
            2 => Ok(DownsampleScale::ScaleFactor2),
            4 => Ok(DownsampleScale::ScaleFactor4),
            8 => Ok(DownsampleScale::ScaleFactor8),
            _ => Err(anyhow!("Invalid scale factor: {}", num)),
        }
    }
}

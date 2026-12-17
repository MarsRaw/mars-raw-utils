// ////////////////////////////////////
// /// Functions for supporting instrument lists
// ////////////////////////////////////

use anyhow::{Result, anyhow};
use std::collections::HashMap;

use crate::constants;

pub struct InstrumentMap {
    pub map: HashMap<&'static str, Vec<&'static str>>,
}

impl InstrumentMap {
    pub fn is_name_a_remote_instrument(&self, instrument: &str) -> bool {
        for rem_inst_list in self.map.values() {
            for s in rem_inst_list.iter() {
                if &instrument == s {
                    return true;
                }
            }
        }
        false
    }

    pub fn remote_instrument_names(&self) -> Vec<String> {
        self.map
            .values()
            .flatten()
            .map(|i| i.to_string())
            .collect::<Vec<String>>()
    }

    pub fn find_remote_instrument_names(&self, instrument: &str) -> Result<Vec<String>> {
        let mut inst_list: Vec<String> = Vec::new();
        if self.is_name_a_remote_instrument(instrument) {
            inst_list.push(String::from(instrument));
            return Ok(inst_list);
        }

        if self.map.contains_key(instrument) {
            let sublist = self.map.get(instrument).unwrap();
            inst_list.extend(sublist.iter().map(|&i| String::from(i)));
        }

        if !inst_list.is_empty() {
            Ok(inst_list)
        } else {
            Err(anyhow!(constants::status::UNSUPPORTED_INSTRUMENT))
        }
    }

    pub fn find_remote_instrument_names_fromlist(
        &self,
        instrument_inputs: &[String],
    ) -> Result<Vec<String>> {
        let mut inst_list: Vec<String> = Vec::new();

        for c in instrument_inputs.iter() {
            let found_list_res = self.find_remote_instrument_names(c);
            let res = match found_list_res {
                Err(_e) => return Err(anyhow!(constants::status::UNSUPPORTED_INSTRUMENT)),
                Ok(v) => v,
            };
            inst_list.extend(res);
        }

        if !inst_list.is_empty() {
            Ok(inst_list)
        } else {
            Err(anyhow!(constants::status::UNSUPPORTED_INSTRUMENT))
        }
    }

    pub fn print_instruments(&self) {
        for (key, rem_inst_list) in &self.map {
            println!("{}", key);
            for s in rem_inst_list.iter() {
                println!("  {}", s);
            }
        }
    }
}

#[test]
fn test_is_name_a_remote_instrument() {
    let instrument_list = InstrumentMap {
        map: [
            (
                "HAZ_FRONT",
                vec!["FHAZ_RIGHT_A", "FHAZ_LEFT_A", "FHAZ_RIGHT_B", "FHAZ_LEFT_B"],
            ),
            (
                "HAZ_REAR",
                vec!["RHAZ_RIGHT_A", "RHAZ_LEFT_A", "RHAZ_RIGHT_B", "RHAZ_LEFT_B"],
            ),
            ("NAV_LEFT", vec!["NAV_LEFT_A", "NAV_LEFT_B"]),
            ("NAV_RIGHT", vec!["NAV_RIGHT_A", "NAV_RIGHT_B"]),
            ("CHEMCAM", vec!["CHEMCAM_RMI"]),
            ("MARDI", vec!["MARDI"]),
            ("MAHLI", vec!["MAHLI"]),
            ("MASTCAM", vec!["MAST_LEFT", "MAST_RIGHT"]),
        ]
        .iter()
        .cloned()
        .collect(),
    };

    assert!(instrument_list.is_name_a_remote_instrument("MAHLI"));
    assert!(!instrument_list.is_name_a_remote_instrument("CHEMCAM"));
    assert!(instrument_list.is_name_a_remote_instrument("CHEMCAM_RMI"));
}

#[test]
fn test_find_remote_instrument_names_fromlist() {
    let instrument_list = InstrumentMap {
        map: [
            (
                "HAZ_FRONT",
                vec!["FHAZ_RIGHT_A", "FHAZ_LEFT_A", "FHAZ_RIGHT_B", "FHAZ_LEFT_B"],
            ),
            (
                "HAZ_REAR",
                vec!["RHAZ_RIGHT_A", "RHAZ_LEFT_A", "RHAZ_RIGHT_B", "RHAZ_LEFT_B"],
            ),
            ("NAV_LEFT", vec!["NAV_LEFT_A", "NAV_LEFT_B"]),
            ("NAV_RIGHT", vec!["NAV_RIGHT_A", "NAV_RIGHT_B"]),
            ("CHEMCAM", vec!["CHEMCAM_RMI"]),
            ("MARDI", vec!["MARDI"]),
            ("MAHLI", vec!["MAHLI"]),
            ("MASTCAM", vec!["MAST_LEFT", "MAST_RIGHT"]),
        ]
        .iter()
        .cloned()
        .collect(),
    };

    let list: Vec<&str> = vec!["NAV_LEFT", "CHEMCAM"];

    let string_lis: Vec<String> = list.iter().map(|s| String::from(*s)).collect();
    let remote_instruments = instrument_list
        .find_remote_instrument_names_fromlist(&string_lis)
        .unwrap();

    let expected_list = vec!["NAV_LEFT_A", "NAV_LEFT_B", "CHEMCAM_RMI"];
    assert_eq!(remote_instruments, expected_list);
}

#[test]
#[should_panic]
fn test_find_remote_instrument_names_fromlist_invalid() {
    let instrument_list = InstrumentMap {
        map: [
            (
                "HAZ_FRONT",
                vec!["FHAZ_RIGHT_A", "FHAZ_LEFT_A", "FHAZ_RIGHT_B", "FHAZ_LEFT_B"],
            ),
            (
                "HAZ_REAR",
                vec!["RHAZ_RIGHT_A", "RHAZ_LEFT_A", "RHAZ_RIGHT_B", "RHAZ_LEFT_B"],
            ),
            ("NAV_LEFT", vec!["NAV_LEFT_A", "NAV_LEFT_B"]),
            ("NAV_RIGHT", vec!["NAV_RIGHT_A", "NAV_RIGHT_B"]),
            ("CHEMCAM", vec!["CHEMCAM_RMI"]),
            ("MARDI", vec!["MARDI"]),
            ("MAHLI", vec!["MAHLI"]),
            ("MASTCAM", vec!["MAST_LEFT", "MAST_RIGHT"]),
        ]
        .iter()
        .cloned()
        .collect(),
    };

    let list: Vec<&str> = vec!["NAV_LEFT", "CHEMCAM", "FOO"];

    let string_lis: Vec<String> = list.iter().map(|s| String::from(*s)).collect();
    let _remote_instruments = instrument_list
        .find_remote_instrument_names_fromlist(&string_lis)
        .unwrap();
}

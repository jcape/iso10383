//! Integration test that verifies parsing of successive XML files

use iso10383_parser::MicList;
use quick_xml::de;
use std::{fs::File, io::BufReader, path::PathBuf};

const BASE_PATH: &str = env!("CARGO_MANIFEST_DIR");
const TESTS_DIR: &str = "tests";

#[yare::parameterized(
    feb2025 = {"2025-02-10.xml", 2733},
    mar2025 = {"2025-03-10.xml", 2745},
    may2025 = {"2025-05-12.xml", 2767},
    jun2025 = {"2025-06-10.xml", 2776},
    aug2025 = {"2025-08-11.xml", 2794},
    sep2025 = {"2025-09-08.xml", 2796},
    oct2025 = {"2025-10-13.xml", 2798},
    nov2025 = {"2025-11-14.xml", 2805},
    dec2025 = {"2025-12-08.xml", 2809},
    jan2026 = {"2026-01-12.xml", 2811},
    feb2026 = {"2026-02-09.xml", 2817},
    aug2026 = {"2026-08-10.xml", 2875},
    sep2026 = {"2026-09-14.xml", 2883},
    oct2026 = {"2026-10-12.xml", 2889},
    nov2026 = {"2026-11-09.xml", 2893},
    dec2026 = {"2026-12-14.xml", 2904},
)]
fn all_historical(file: &str, count: usize) {
    let filepath = PathBuf::from(BASE_PATH).join(TESTS_DIR).join(file);

    let handle = File::open(&filepath).expect("Could not create XML Reader");
    let reader = BufReader::new(handle);

    let output = de::from_reader::<_, MicList>(reader).expect("Could not parse XML");

    assert_eq!(count, output.len());
}

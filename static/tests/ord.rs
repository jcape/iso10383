//! Tests for the ordering of codes.

use iso10383_static::Code;

/// Codes sort alphabetically, regardless of the platform's endianness.
#[test]
fn sorts_alphabetically() {
    // The last letters are in the reverse order of the first letters.
    let mut codes = [Code::Xase, Code::Iexg];
    codes.sort_unstable();

    assert_eq!([Code::Iexg, Code::Xase], codes);
}

/// The code order matches the MIC order for every known code.
#[cfg(feature = "details")]
#[test]
fn matches_mic_order() {
    let mut by_code = iso10383_static::ALL_MICS.map(|record| record.code);
    let mut by_mic = by_code;
    by_code.sort_unstable();
    by_mic.sort_unstable_by(|lhs, rhs| lhs.as_mic().cmp(rhs.as_mic()));

    assert_eq!(by_mic, by_code);
}

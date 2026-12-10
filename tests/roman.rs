#[path = "../src/roman.rs"]
mod roman;

use roman::{parse_roman, to_roman, RomanError};

#[test]
fn accepts_canonical_subtractive_forms() {
    let cases = [
        ("IV", 4),
        ("IX", 9),
        ("XL", 40),
        ("XC", 90),
        ("CD", 400),
        ("CM", 900),
        ("MCMXCIV", 1994),
        ("MMMCMXCIX", 3999),
    ];
    for (text, expected) in cases {
        assert_eq!(parse_roman(text), Ok(expected), "{}", text);
    }
}

#[test]
fn rejects_repeated_or_misplaced_symbols() {
    assert_eq!(parse_roman("IIII"), Err(RomanError::NonCanonical(String::from("IIII"))));
    assert_eq!(parse_roman("VX"), Err(RomanError::NonCanonical(String::from("VX"))));
    assert_eq!(parse_roman("IC"), Err(RomanError::NonCanonical(String::from("IC"))));
    assert_eq!(parse_roman("XD"), Err(RomanError::NonCanonical(String::from("XD"))));
}

#[test]
fn rejects_invalid_characters_and_empty_input() {
    assert_eq!(parse_roman("iv"), Err(RomanError::InvalidCharacter('i')));
    assert_eq!(parse_roman(""), Err(RomanError::Empty));
    assert_eq!(parse_roman("   "), Err(RomanError::Empty));
}

#[test]
fn rejects_out_of_range_values() {
    assert_eq!(parse_roman("MMMM"), Err(RomanError::OutOfRange(4000)));
    assert_eq!(to_roman(0), Err(RomanError::Unrepresentable(0)));
    assert_eq!(to_roman(4000), Err(RomanError::Unrepresentable(4000)));
}

#[test]
fn round_trips_supported_values() {
    for value in [1, 4, 9, 14, 40, 90, 400, 900, 1994, 2024, 3999] {
        let numeral = to_roman(value).expect("value should format");
        assert_eq!(parse_roman(&numeral), Ok(value));
    }
}

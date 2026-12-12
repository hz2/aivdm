//! Kani harnesses for the sentence parser.
//!
//! The parser is checked on literal lines only. A symbolic line is out of
//! reach: `str::trim` and `str::from_utf8` over unconstrained bytes exhaust
//! 3 GB or run past 15 minutes, even at 15 bytes.

use super::sentence::Sentence;
use crate::error::NmeaError;

const VALID_LINE: &str = "!AIVDM,1,1,,B,15M67FC000G?ufbE`FepT@3n00Sa,0*5C";

#[kani::proof]
#[kani::unwind(52)]
fn valid_sentence_parses() {
    let sentence = Sentence::parse(VALID_LINE).unwrap();
    assert_eq!(sentence.fragment_count, 1);
    assert_eq!(sentence.fill_bits, 0);
    assert_eq!(sentence.payload.len(), 28);
}

#[kani::proof]
#[kani::unwind(52)]
fn wrong_checksum_is_a_mismatch() {
    let result = Sentence::parse("!AIVDM,1,1,,B,15M67FC000G?ufbE`FepT@3n00Sa,0*5D");
    assert!(matches!(
        result,
        Err(NmeaError::ChecksumMismatch {
            expected: 0x5D,
            actual: 0x5C
        })
    ));
}

#[kani::proof]
#[kani::unwind(30)]
fn missing_start_is_malformed() {
    let result = Sentence::parse("AIVDM,1,1,,B,0,0*00");
    assert_eq!(result, Err(NmeaError::MalformedSentence));
}

#[kani::proof]
#[kani::unwind(30)]
fn missing_checksum_marker_is_malformed() {
    let result = Sentence::parse("!AIVDM,1,1,,B,0,0");
    assert_eq!(result, Err(NmeaError::MalformedSentence));
}

#[kani::proof]
#[kani::unwind(30)]
fn short_checksum_is_malformed() {
    let result = Sentence::parse("!AIVDM,1,1,,B,0,0*5");
    assert_eq!(result, Err(NmeaError::MalformedSentence));
}

#[kani::proof]
#[kani::unwind(30)]
fn empty_line_is_malformed() {
    let result = Sentence::parse("");
    assert_eq!(result, Err(NmeaError::MalformedSentence));
}

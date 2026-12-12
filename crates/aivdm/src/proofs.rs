//! Kani harnesses for the top-level decode entry points.
//!
//! The whole-decoder proof does not fit in 3 GB (see the README), so the
//! layers are proved separately: sentence parsing in `nmea::proofs`, each
//! message decoder in `message::proofs`, and here the glue between them.

use super::*;
use crate::error::NmeaError;

const VALID_PAYLOAD: &[u8] = b"15M67FC000G?ufbE`FepT@3n00Sa";

// stands in for the payload decoder in the rejection proofs: those lines must
// fail in the sentence layer, so any decode result would be a bug
fn decode_never_reached(_armored: &[u8], _fill_bits: u8) -> Result<AisMessage, AisError> {
    Err(AisError::IncompleteFragment)
}

// a real payload decodes to the expected message, with no stubs
#[kani::proof]
#[kani::unwind(66)]
fn valid_payload_decodes_ok() {
    let message = decode_payload(VALID_PAYLOAD, 0).unwrap();
    assert_eq!(message.message_type(), 1);
    assert_eq!(message.mmsi().raw(), 366_053_209);
}

#[kani::proof]
#[kani::unwind(52)]
#[kani::stub(decode_payload, decode_never_reached)]
fn wrong_checksum_line_is_rejected() {
    let line = "!AIVDM,1,1,,B,15M67FC000G?ufbE`FepT@3n00Sa,0*5D";
    assert!(matches!(
        decode_line(line),
        Err(AisError::Nmea(NmeaError::ChecksumMismatch { .. }))
    ));
}

#[kani::proof]
#[kani::unwind(52)]
#[kani::stub(decode_payload, decode_never_reached)]
fn malformed_line_is_rejected() {
    let line = "AIVDM,1,1,,B,15M67FC000G?ufbE`FepT@3n00Sa,0*5C";
    assert_eq!(
        decode_line(line),
        Err(AisError::Nmea(NmeaError::MalformedSentence))
    );
}

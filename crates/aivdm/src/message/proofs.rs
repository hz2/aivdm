//! Kani harnesses: each message decoder never panics on any short payload.
//!
//! The whole-decoder proof does not fit in memory, so each type is proved on
//! its own. `BitReader::read_u64` is replaced by its verified contract, so
//! the per-bit loop is never unrolled.

use super::*;

// one harness per decoder over any armored payload of up to `$chars` chars
macro_rules! decode_never_panics {
    ($name:ident, $chars:expr, $unwind:expr, |$r:ident| $call:expr) => {
        #[kani::proof]
        #[kani::unwind($unwind)]
        #[kani::stub_verified(BitReader::read_u64)]
        fn $name() {
            let buf: [u8; $chars] = kani::any();
            let len: usize = kani::any();
            kani::assume(len <= $chars);
            let fill_bits: u8 = kani::any();
            let mut $r = BitReader::new(&buf[..len], fill_bits);
            // the six-bit message type field was consumed by the dispatcher
            if $r.skip(6).is_ok() {
                let result: Result<_, MessageError> = $call;
                kani::cover!(result.is_ok());
                kani::cover!(matches!(result, Err(MessageError::Bit(_))));
            }
        }
    };
}

decode_never_panics!(position_report_a_decode, 28, 31, |r| {
    PositionReportClassA::decode(1, &mut r)
});
decode_never_panics!(base_station_decode, 28, 31, |r| BaseStationReport::decode(
    4, &mut r
));
decode_never_panics!(static_voyage_decode, 71, 74, |r| StaticVoyageData::decode(
    &mut r
));
decode_never_panics!(binary_addressed_decode, 40, 43, |r| {
    BinaryAddressedMessage::decode(&mut r)
});
decode_never_panics!(acknowledge_decode, 28, 31, |r| Acknowledge::decode(
    7, &mut r
));
decode_never_panics!(binary_broadcast_decode, 40, 43, |r| {
    BinaryBroadcastMessage::decode(&mut r)
});
decode_never_panics!(sar_aircraft_decode, 28, 31, |r| {
    SarAircraftPositionReport::decode(&mut r)
});
decode_never_panics!(utc_inquiry_decode, 12, 15, |r| UtcDateInquiry::decode(
    &mut r
));
decode_never_panics!(safety_addressed_decode, 40, 43, |r| {
    SafetyRelatedAddressed::decode(&mut r)
});
decode_never_panics!(safety_broadcast_decode, 40, 43, |r| {
    SafetyRelatedBroadcast::decode(&mut r)
});
decode_never_panics!(interrogation_decode, 27, 30, |r| Interrogation::decode(
    &mut r
));
decode_never_panics!(assignment_command_decode, 24, 27, |r| {
    AssignmentModeCommand::decode(&mut r)
});
decode_never_panics!(dgnss_broadcast_decode, 40, 43, |r| {
    DgnssBroadcastMessage::decode(&mut r)
});
decode_never_panics!(position_report_b_decode, 28, 31, |r| {
    PositionReportClassB::decode(&mut r)
});
decode_never_panics!(position_report_b_ext_decode, 52, 55, |r| {
    PositionReportClassBExtended::decode(&mut r)
});
decode_never_panics!(data_link_decode, 27, 30, |r| DataLinkManagement::decode(
    &mut r
));

decode_never_panics!(channel_management_decode, 28, 31, |r| {
    ChannelManagement::decode(&mut r)
});
decode_never_panics!(group_assignment_decode, 27, 30, |r| {
    GroupAssignmentCommand::decode(&mut r)
});
decode_never_panics!(static_data_report_decode, 28, 31, |r| {
    StaticDataReport::decode(&mut r)
});
decode_never_panics!(single_slot_binary_decode, 40, 43, |r| {
    SingleSlotBinaryMessage::decode(&mut r)
});
decode_never_panics!(multi_slot_binary_decode, 40, 43, |r| {
    MultiSlotBinaryMessage::decode(&mut r)
});
decode_never_panics!(long_range_decode, 16, 19, |r| LongRangeBroadcast::decode(
    &mut r
));

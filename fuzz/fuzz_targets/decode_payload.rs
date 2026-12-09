#![no_main]
// first byte picks the fill bits; the rest is the armored payload, no checksum in the way
use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    if let Some((&fill, payload)) = data.split_first() {
        let _ = aivdm::decode_payload(payload, fill);
    }
});

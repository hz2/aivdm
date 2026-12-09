//! Browser demo for aivdm. The page writes its input into the input buffer,
//! calls [`decode`], and reads the result text back out of the output buffer.
//! No wasm-bindgen: three exports and a few lines of JavaScript.

use std::cell::RefCell;

const INPUT_CAP: usize = 4096;

thread_local! {
    static INPUT: RefCell<Vec<u8>> = RefCell::new(vec![0; INPUT_CAP]);
    static OUTPUT: RefCell<String> = const { RefCell::new(String::new()) };
}

/// Returns the address of the input buffer the page writes into.
#[unsafe(no_mangle)]
pub extern "C" fn input_ptr() -> *mut u8 {
    INPUT.with(|b| b.borrow_mut().as_mut_ptr())
}

/// Decodes the first `len` bytes of the input buffer and returns the length
/// of the result text, which [`output_ptr`] points at.
#[unsafe(no_mangle)]
pub extern "C" fn decode(len: usize) -> usize {
    let text = INPUT.with(|b| {
        let b = b.borrow();
        let s = core::str::from_utf8(&b[..len.min(INPUT_CAP)]).unwrap_or("");
        render(s.trim())
    });
    OUTPUT.with(|o| {
        *o.borrow_mut() = text;
        o.borrow().len()
    })
}

/// Returns the address of the last result text.
#[unsafe(no_mangle)]
pub extern "C" fn output_ptr() -> *const u8 {
    OUTPUT.with(|o| o.borrow().as_ptr())
}

fn render(line: &str) -> String {
    match aivdm::decode_line(line) {
        Ok(msg) => format!("{}\n--- decoded fields ---\n{msg:#?}", summary(&msg)),
        Err(e) => format!("error: {e}"),
    }
}

// one plain-language line per message, in everyday units
fn summary(msg: &aivdm::AisMessage) -> String {
    let mut parts = vec![format!("type {}, MMSI {}", msg.message_type(), msg.mmsi())];
    if let Some(p) = msg.position() {
        let ns = if p.latitude < 0.0 { 'S' } else { 'N' };
        let ew = if p.longitude < 0.0 { 'W' } else { 'E' };
        parts.push(format!(
            "position {:.5} {ns}, {:.5} {ew}",
            p.latitude.abs(),
            p.longitude.abs()
        ));
    }
    if let Some(s) = msg.sog_knots() {
        parts.push(format!("speed {s:.1} kt"));
    }
    if let Some(c) = msg.cog_degrees() {
        parts.push(format!("course {c:.1} deg"));
    }
    if let Some(h) = msg.heading_degrees() {
        parts.push(format!("heading {h} deg"));
    }
    if let Some(n) = msg.navigation_status() {
        parts.push(format!("status {n:?}"));
    }
    parts.join("\n")
}

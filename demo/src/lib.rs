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
        Ok(msg) => format!("{msg:#?}"),
        Err(e) => format!("error: {e}"),
    }
}

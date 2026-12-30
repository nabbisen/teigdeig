//! The clock and the random generator of the runtime.
//!
//! Both answer with `None` where the runtime has nothing usable. A Worker
//! asks once when it starts to answer a request, and answers nothing
//! without them: an identifier is a time and a random number, and neither
//! is replaced by a constant.

use teigdeig_core::time::Timestamp;
use worker::js_sys::{Function, Reflect, Uint8Array};
use worker::wasm_bindgen::{JsCast, JsValue};

/// How many random bytes an identifier takes: 80 bits.
const RANDOM_BYTES: usize = 10;

/// The time of the runtime's clock. In a Worker the clock stands still
/// while a request computes and moves when the request waits for a store.
#[must_use]
pub fn now() -> Option<Timestamp> {
    i64::try_from(worker::Date::now().as_millis())
        .ok()
        .and_then(Timestamp::from_millis)
}

/// Random bytes from the runtime's generator, without a line of `unsafe`:
/// the function is found on the global object and called.
fn random_bytes() -> Result<[u8; RANDOM_BYTES], JsValue> {
    let crypto = Reflect::get(&worker::js_sys::global(), &JsValue::from_str("crypto"))?;
    let function: Function =
        Reflect::get(&crypto, &JsValue::from_str("getRandomValues"))?.dyn_into()?;
    let array = Uint8Array::new_with_length(RANDOM_BYTES as u32);
    function.call1(&crypto, &array)?;
    let mut bytes = [0_u8; RANDOM_BYTES];
    array.copy_to(&mut bytes);
    Ok(bytes)
}

/// 80 random bits from the runtime's generator.
#[must_use]
pub fn random() -> Option<u128> {
    let bytes = random_bytes().ok()?;
    Some(
        bytes
            .iter()
            .fold(0_u128, |number, byte| (number << 8) | u128::from(*byte)),
    )
}

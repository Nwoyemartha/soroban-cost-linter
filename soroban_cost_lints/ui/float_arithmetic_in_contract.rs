// Test fixture for float_arithmetic_in_contract
//
// Floating-point arithmetic inside contract code should be flagged.
// Prefer fixed-point integer arithmetic on wasm32 to avoid expensive
// float emulation and ensure deterministic behavior.

// ===========================================================================
//  Triggering cases — these MUST produce the float_arithmetic_in_contract warning
// ===========================================================================

fn bad_f32_add(a: f32, b: f32) -> f32 {
    a + b //~ WARNING floating-point arithmetic in contract code
}

fn bad_f64_add(a: f64, b: f64) -> f64 {
    a + b //~ WARNING floating-point arithmetic in contract code
}

fn bad_f64_sub(a: f64, b: f64) -> f64 {
    a - b //~ WARNING floating-point arithmetic in contract code
}

fn bad_f64_mul(a: f64, b: f64) -> f64 {
    a * b //~ WARNING floating-point arithmetic in contract code
}

fn bad_f64_div(a: f64, b: f64) -> f64 {
    a / b //~ WARNING floating-point arithmetic in contract code
}

fn bad_f64_rem(a: f64, b: f64) -> f64 {
    a % b //~ WARNING floating-point arithmetic in contract code
}

fn bad_f32_mul(a: f32, b: f32) -> f32 {
    a * b //~ WARNING floating-point arithmetic in contract code
}

// Compound assignment operators
fn bad_f64_add_assign(mut x: f64, y: f64) {
    x += y; //~ WARNING floating-point arithmetic in contract code
}

fn bad_f64_sub_assign(mut x: f64, y: f64) {
    x -= y; //~ WARNING floating-point arithmetic in contract code
}

fn bad_f64_mul_assign(mut x: f64, y: f64) {
    x *= y; //~ WARNING floating-point arithmetic in contract code
}

fn bad_f64_div_assign(mut x: f64, y: f64) {
    x /= y; //~ WARNING floating-point arithmetic in contract code
}

fn bad_f64_rem_assign(mut x: f64, y: f64) {
    x %= y; //~ WARNING floating-point arithmetic in contract code
}

// Float method calls
fn bad_powf(base: f64, exp: f64) -> f64 {
    base.powf(exp) //~ WARNING floating-point arithmetic in contract code
}

fn bad_sqrt(x: f64) -> f64 {
    x.sqrt() //~ WARNING floating-point arithmetic in contract code
}

fn bad_abs(x: f64) -> f64 {
    x.abs() //~ WARNING floating-point arithmetic in contract code
}

fn bad_floor(x: f64) -> f64 {
    x.floor() //~ WARNING floating-point arithmetic in contract code
}

fn bad_ceil(x: f64) -> f64 {
    x.ceil() //~ WARNING floating-point arithmetic in contract code
}

fn bad_round(x: f64) -> f64 {
    x.round() //~ WARNING floating-point arithmetic in contract code
}

fn bad_mul_add(a: f64, b: f64, c: f64) -> f64 {
    a.mul_add(b, c) //~ WARNING floating-point arithmetic in contract code
}

fn bad_hypot(x: f64, y: f64) -> f64 {
    x.hypot(y) //~ WARNING floating-point arithmetic in contract code
}

fn bad_f32_sqrt(x: f32) -> f32 {
    x.sqrt() //~ WARNING floating-point arithmetic in contract code
}

fn bad_powi(base: f64, exp: i32) -> f64 {
    base.powi(exp) //~ WARNING floating-point arithmetic in contract code
}

fn bad_cbrt(x: f64) -> f64 {
    x.cbrt() //~ WARNING floating-point arithmetic in contract code
}

// ===========================================================================
//  Non-triggering cases — these MUST NOT produce a warning
// ===========================================================================

// Integer arithmetic is fine
fn good_integer_add(a: u64, b: u64) -> u64 {
    a + b
}

fn good_integer_mul(a: i32, b: i32) -> i32 {
    a * b
}

// Integer method calls are fine
fn good_u64_method(x: u64) -> u64 {
    x.count_ones() as u64
}

// Explicit suppression
#[allow(float_arithmetic_in_contract)]
fn allowed_float_add(a: f64, b: f64) -> f64 {
    a + b
}

fn main() {}

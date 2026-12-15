//! The floating-point functions whose results depend on a maths library.
//!
//! Every call in the crate goes through this module. Each function calls the
//! [`libm`](https://docs.rs/libm) crate, a pure-Rust maths library, so a
//! given `libm` version gives the same bits on every target: Linux, macOS
//! and Windows on x86_64 and aarch64, and WebAssembly. The `f64` methods of
//! the same names call the platform's maths library instead, and those can
//! differ in the last bit from one platform to the next.
//!
//! `sqrt`, `abs`, `floor`, `round`, `%` and the degree and radian
//! conversions stay on the `f64` methods. IEEE 754 defines their results
//! exactly, so every target agrees already.
//!
//! `clippy.toml` disallows the `f64` and `f32` methods that this module
//! replaces, so a new call site cannot bypass it.

/// `x` raised to the power `y`. Replaces `f64::powf`.
#[inline]
pub(crate) fn pow(x: f64, y: f64) -> f64 {
    libm::pow(x, y)
}

/// `x` raised to the integer power `n`. Replaces `f64::powi`.
///
/// The standard library leaves the precision of `f64::powi` unspecified: the
/// compiler can expand it into multiplications in an order of its choosing,
/// or call a runtime function. This is square-and-multiply in a fixed order,
/// so every target does the same multiplications.
#[inline]
pub(crate) fn powi(x: f64, n: i32) -> f64 {
    let mut base = x;
    let mut exponent = n.unsigned_abs();
    let mut result = 1.0;
    loop {
        if exponent & 1 == 1 {
            result *= base;
        }
        exponent >>= 1;
        if exponent == 0 {
            break;
        }
        base *= base;
    }
    if n < 0 {
        1.0 / result
    } else {
        result
    }
}

/// The cube root of `x`. Replaces `f64::cbrt`.
#[inline]
pub(crate) fn cbrt(x: f64) -> f64 {
    libm::cbrt(x)
}

/// `e` raised to the power `x`. Replaces `f64::exp`.
#[inline]
pub(crate) fn exp(x: f64) -> f64 {
    libm::exp(x)
}

/// The natural logarithm of `x`. Replaces `f64::ln`.
#[inline]
pub(crate) fn ln(x: f64) -> f64 {
    libm::log(x)
}

/// The sine of `x` radians. Replaces `f64::sin`.
#[inline]
pub(crate) fn sin(x: f64) -> f64 {
    libm::sin(x)
}

/// The cosine of `x` radians. Replaces `f64::cos`.
#[inline]
pub(crate) fn cos(x: f64) -> f64 {
    libm::cos(x)
}

/// The arcsine of `x`, in radians. Replaces `f64::asin`.
#[inline]
pub(crate) fn asin(x: f64) -> f64 {
    libm::asin(x)
}

/// The angle of the point `(x, y)` from the positive x axis, in radians.
/// Replaces `y.atan2(x)`.
#[inline]
pub(crate) fn atan2(y: f64, x: f64) -> f64 {
    libm::atan2(y, x)
}

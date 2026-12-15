//! Pins exact results of the maths that goes through `libm`.
//!
//! culors calls the `libm` crate for `pow`, `cbrt`, `exp`, `ln`, `sin`,
//! `cos`, `asin` and `atan2`, so these results are the same bits on every
//! target. CI runs this file on Linux, macOS, Windows and WebAssembly. A
//! failure on one target only means a call bypasses `src/math.rs`. A failure
//! on every target after a dependency update means `libm` changed its
//! results: check the change, then update the pinned values.

use culors::spaces::{Dlab, LinearRgb, Oklab, Oklch, Rgb};
use culors::{difference_ciede2000, easing_smoothstep_inverse, Color};

const MODES: &[&str] = &[
    "a98",
    "cubehelix",
    "dlab",
    "dlch",
    "hsi",
    "hsl",
    "hsv",
    "hwb",
    "itp",
    "jab",
    "jch",
    "lab",
    "lab65",
    "lch",
    "lch65",
    "lchuv",
    "lrgb",
    "luv",
    "okhsl",
    "okhsv",
    "oklab",
    "oklch",
    "p3",
    "prophoto",
    "rec2020",
    "rgb",
    "xyb",
    "xyz50",
    "xyz65",
    "yiq",
];

/// Asserts that `value` has exactly the bits `expected`.
#[track_caller]
fn pin(label: &str, value: f64, expected: u64) {
    assert_eq!(
        value.to_bits(),
        expected,
        "{label} = {value} has bits {:#018x}",
        value.to_bits()
    );
}

fn rgb(r: f64, g: f64, b: f64) -> Rgb {
    Rgb {
        r,
        g,
        b,
        alpha: None,
    }
}

/// FNV-1a over every grid colour converted to every mode and back to sRGB.
/// `Debug` prints each `f64` as the shortest string that parses back to the
/// same bits, so the hash covers every bit of every channel.
fn grid_hash() -> u64 {
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    let mut feed = |color: &Color| {
        for byte in format!("{color:?}").bytes() {
            hash ^= u64::from(byte);
            hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
        }
    };
    let steps = 7;
    for ri in 0..steps {
        for gi in 0..steps {
            for bi in 0..steps {
                let step = (steps - 1) as f64;
                let source = Color::Rgb(rgb(ri as f64 / step, gi as f64 / step, bi as f64 / step));
                for mode in MODES {
                    let there = source.convert_to(mode).expect("known mode");
                    let back = there.convert_to("rgb").expect("known mode");
                    feed(&there);
                    feed(&back);
                }
            }
        }
    }
    hash
}

#[test]
fn pow_srgb_transfer() {
    let lrgb = LinearRgb::from(rgb(0.25, 0.5, 0.75));
    pin("lrgb.r", lrgb.r, 0x3faa_0c6e_3db0_c475);
    pin("lrgb.g", lrgb.g, 0x3fcb_65b3_392f_5354);
    pin("lrgb.b", lrgb.b, 0x3fe0_b87f_1f37_fa9e);
}

#[test]
fn cbrt_oklab() {
    let lab = Oklab::from(rgb(0.25, 0.5, 0.75));
    pin("lab.l", lab.l, 0x3fe2_bcd4_42f1_377a);
    pin("lab.a", lab.a, 0xbfa4_2e38_410d_7a38);
    pin("lab.b", lab.b, 0xbfbc_8b99_1df0_8f90);
}

#[test]
fn atan2_oklch_hue() {
    let lch = Oklch::from(rgb(0.25, 0.5, 0.75));
    pin("lch.c", lch.c, 0x3fbe_46b4_ca54_b38d);
    pin("lch.h", lch.h, 0x406f_5109_3bde_4cc0);
}

#[test]
fn sin_cos_oklch_to_oklab() {
    let lab = Oklab::from(Oklch {
        l: 0.7,
        c: 0.15,
        h: 30.0,
        alpha: None,
    });
    pin("lab.a", lab.a, 0x3fc0_a0b0_2501_c79a);
    pin("lab.b", lab.b, 0x3fb3_3333_3333_3332);
}

#[test]
fn exp_ln_dlab() {
    let d = Dlab::from(rgb(0.25, 0.5, 0.75));
    pin("d.l", d.l, 0x404c_0bda_f439_35ee);
    pin("d.a", d.a, 0xc001_64a2_3d63_9c18);
    pin("d.b", d.b, 0xc03d_10cc_aa13_575a);
    let back = Color::Dlab(d).convert_to("rgb").expect("known mode");
    let Color::Rgb(back) = back else {
        unreachable!("convert_to(\"rgb\") returns Color::Rgb")
    };
    pin("back.r", back.r, 0x3fcf_ffff_ffff_ffde);
}

#[test]
fn asin_smoothstep_inverse() {
    let v = easing_smoothstep_inverse()(0.3);
    pin("smoothstep_inverse(0.3)", v, 0x3fd7_3f9c_5910_b436);
}

#[test]
fn powi_ciede2000() {
    let de = difference_ciede2000(1.0, 1.0, 1.0);
    let v = de(
        &Color::Rgb(rgb(0.25, 0.5, 0.75)),
        &Color::Rgb(rgb(0.75, 0.5, 0.25)),
    );
    pin("ciede2000", v, 0x4046_23ee_af76_e575);
}

#[test]
fn every_mode_round_trip() {
    let hash = grid_hash();
    assert_eq!(hash, 0x500f_f19c_e164_1234, "grid hash {hash:#018x}");
}

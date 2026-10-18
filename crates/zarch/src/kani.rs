//! Bounded proofs over the numeric kernel, compiled only by `cargo kani` (which sets `cfg(kani)`).
//! Each harness names its bound. Each has a `_twin_must_fail` sibling under the same assumptions
//! asserting something false, so Kani must report the twin FAILED: a twin that passes means the
//! assumptions admit no input and the harness proved nothing.
//!
//! `kani::assume` appears only where the public API documents the precondition; each use cites it.

use crate::decimal::{self, MINUS, PLUS};
use crate::hfp::{Hfp, Precision, Rounding};
use crate::wide::{signed_i128, U256};

// ---------------------------------------------------------------------------------------------
// Packed decimal: `tp` and `decode` are total over every byte image of a declared width.
// ---------------------------------------------------------------------------------------------

fn packed_decode_total<const N: usize>() {
    let b: [u8; N] = kani::any();
    let _ = decimal::tp(&b);
    let _ = decimal::decode(&b);
}

#[kani::proof]
#[kani::unwind(6)]
fn decimal_decode_total_packed_width_1_to_4() {
    packed_decode_total::<1>();
    packed_decode_total::<2>();
    packed_decode_total::<3>();
    packed_decode_total::<4>();
}

#[kani::proof]
#[kani::unwind(6)]
fn decimal_decode_total_packed_width_1_to_4_twin_must_fail() {
    let b: [u8; 4] = kani::any();
    // False: X'0000000C' is a valid packed zero.
    assert!(decimal::decode(&b).is_err());
}

// ---------------------------------------------------------------------------------------------
// Packed decimal: `encode(decode(b)) == b` for every `b` in `encode`'s image.
// ---------------------------------------------------------------------------------------------

/// `b` is a valid packed field whose image `encode` can reproduce byte for byte.
fn assume_packed_in_encode_image<const N: usize>(b: &[u8; N]) -> decimal::Decimal {
    let decoded = decimal::decode(b);
    // Precondition: `b` decodes (TEST DECIMAL condition code 0): the harness is over valid values.
    kani::assume(decoded.is_ok());
    let value = decoded.unwrap_or(decimal::Decimal { negative: false, magnitude: 0 });
    let sign = b[N - 1] & 0xF;
    // Precondition: `encode` "stores `value` with a preferred sign" (decimal.rs, `encode`), so only
    // X'C' and X'D' images are in its range.
    kani::assume(sign == PLUS || sign == MINUS);
    // Precondition: "A zero result is positive unless high-order digits were lost" (decimal.rs,
    // `set_result`), so X'…0D' is not in its range.
    kani::assume(!(value.negative && value.magnitude == 0));
    value
}

fn packed_round_trip<const N: usize>() -> ([u8; N], [u8; N]) {
    let b: [u8; N] = kani::any();
    let value = assume_packed_in_encode_image(&b);
    let mut out = [0u8; N];
    let cc = decimal::encode(&mut out, value).expect("length 1..=16 is valid");
    assert_ne!(cc.0, 3, "a decoded value fits the width it came from");
    (b, out)
}

#[kani::proof]
#[kani::unwind(6)]
fn decimal_encode_decode_round_trip_packed_width_1_to_4() {
    let (b, out) = packed_round_trip::<1>();
    assert_eq!(b, out);
    let (b, out) = packed_round_trip::<2>();
    assert_eq!(b, out);
    let (b, out) = packed_round_trip::<3>();
    assert_eq!(b, out);
    let (b, out) = packed_round_trip::<4>();
    assert_eq!(b, out);
}

#[kani::proof]
#[kani::unwind(6)]
fn decimal_encode_decode_round_trip_packed_width_1_to_4_twin_must_fail() {
    let (b, out) = packed_round_trip::<4>();
    // False for every valid input: the round trip is exact.
    assert_ne!(b, out);
}

// ---------------------------------------------------------------------------------------------
// Zoned decimal: PACK and UNPK are total over every byte image, and UNPK(PACK(z)) == z when the
// zones are the X'F' UNPK writes. `P` is the packed width that holds `Z` digits: ceil((Z + 1) / 2).
// ---------------------------------------------------------------------------------------------

fn zoned_pack_unpk_total<const Z: usize, const P: usize>() {
    let z: [u8; Z] = kani::any();
    let p: [u8; P] = kani::any();
    let mut packed = [0u8; P];
    decimal::pack(&mut packed, &z).expect("lengths 1..=16 are valid");
    let mut zoned = [0u8; Z];
    decimal::unpk(&mut zoned, &p).expect("lengths 1..=16 are valid");
}

#[kani::proof]
#[kani::unwind(18)]
fn decimal_pack_unpk_total_zoned_width_1_to_8() {
    zoned_pack_unpk_total::<1, 1>();
    zoned_pack_unpk_total::<2, 2>();
    zoned_pack_unpk_total::<3, 2>();
    zoned_pack_unpk_total::<4, 3>();
    zoned_pack_unpk_total::<5, 3>();
    zoned_pack_unpk_total::<6, 4>();
    zoned_pack_unpk_total::<7, 4>();
    zoned_pack_unpk_total::<8, 5>();
    // Narrower and wider packed targets than the digits need: digits are dropped or zero-filled.
    zoned_pack_unpk_total::<8, 1>();
    zoned_pack_unpk_total::<8, 16>();
}

#[kani::proof]
#[kani::unwind(18)]
fn decimal_pack_unpk_total_zoned_width_1_to_8_twin_must_fail() {
    let z: [u8; 8] = kani::any();
    let mut packed = [0u8; 5];
    decimal::pack(&mut packed, &z).expect("lengths 1..=16 are valid");
    // False: PACK keeps the digit nibbles, so zoned X'F0F1F2F3F4F5F6C8' packs to X'001234568C'.
    assert_ne!(packed, [0x00, 0x12, 0x34, 0x56, 0x8C]);
}

fn zoned_round_trip<const Z: usize, const P: usize>() -> ([u8; Z], [u8; Z]) {
    let z: [u8; Z] = kani::any();
    // Precondition: UNPK writes "EBCDIC zones (X'F')" (decimal.rs, `unpk`), so only images with
    // X'F' zones in every byte but the last, which carries the sign, are in its range.
    for byte in &z[..Z - 1] {
        kani::assume(byte >> 4 == 0xF);
    }
    let mut packed = [0u8; P];
    decimal::pack(&mut packed, &z).expect("lengths 1..=16 are valid");
    let mut back = [0u8; Z];
    decimal::unpk(&mut back, &packed).expect("lengths 1..=16 are valid");
    (z, back)
}

#[kani::proof]
#[kani::unwind(18)]
fn decimal_unpk_pack_round_trip_zoned_width_1_to_8() {
    let (z, back) = zoned_round_trip::<1, 1>();
    assert_eq!(z, back);
    let (z, back) = zoned_round_trip::<2, 2>();
    assert_eq!(z, back);
    let (z, back) = zoned_round_trip::<3, 2>();
    assert_eq!(z, back);
    let (z, back) = zoned_round_trip::<4, 3>();
    assert_eq!(z, back);
    let (z, back) = zoned_round_trip::<5, 3>();
    assert_eq!(z, back);
    let (z, back) = zoned_round_trip::<6, 4>();
    assert_eq!(z, back);
    let (z, back) = zoned_round_trip::<7, 4>();
    assert_eq!(z, back);
    let (z, back) = zoned_round_trip::<8, 5>();
    assert_eq!(z, back);
}

#[kani::proof]
#[kani::unwind(18)]
fn decimal_unpk_pack_round_trip_zoned_width_1_to_8_twin_must_fail() {
    let (z, back) = zoned_round_trip::<8, 5>();
    // False for every input with X'F' zones: the round trip is exact.
    assert_ne!(z, back);
}

// ---------------------------------------------------------------------------------------------
// Packed decimal instructions: every `Result`-returning instruction is total over every byte image
// at widths 1 and 2 (the `Err` is the contract; a panic is not).
// ---------------------------------------------------------------------------------------------

fn instructions_total<const A: usize, const B: usize>() {
    let a: [u8; A] = kani::any();
    let b: [u8; B] = kani::any();
    let shift: u8 = kani::any();
    let rounding: u8 = kani::any();
    let _ = decimal::cp(&a, &b);
    let mut op1 = a;
    let _ = decimal::zap(&mut op1, &b);
    let mut op1 = a;
    let _ = decimal::ap(&mut op1, &b);
    let mut op1 = a;
    let _ = decimal::sp(&mut op1, &b);
    let mut op1 = a;
    let _ = decimal::mp(&mut op1, &b);
    let mut op1 = a;
    let _ = decimal::dp(&mut op1, &b);
    let mut op1 = a;
    let _ = decimal::srp(&mut op1, shift, rounding);
}

#[kani::proof]
#[kani::unwind(6)]
fn decimal_instructions_total_packed_width_1_to_2() {
    instructions_total::<1, 1>();
    instructions_total::<1, 2>();
    instructions_total::<2, 1>();
    instructions_total::<2, 2>();
}

#[kani::proof]
#[kani::unwind(6)]
fn decimal_instructions_total_packed_width_1_to_2_twin_must_fail() {
    let a: [u8; 2] = kani::any();
    let b: [u8; 1] = kani::any();
    let mut op1 = a;
    // False: X'001C' × X'2C' divides without a check.
    assert!(decimal::dp(&mut op1, &b).is_err());
}

// ---------------------------------------------------------------------------------------------
// HFP: `from_bytes` is total over every 4- and 8-byte image, `to_bytes` inverts it exactly, and
// LOAD ROUNDED / truncation to short are total over every long image.
// ---------------------------------------------------------------------------------------------

#[kani::proof]
#[kani::unwind(10)]
fn hfp_from_bytes_total_short_4_and_long_8() {
    let s: [u8; 4] = kani::any();
    let _ = Hfp::from_bytes(Precision::Short, &s);
    let l: [u8; 8] = kani::any();
    let _ = Hfp::from_bytes(Precision::Long, &l);
}

#[kani::proof]
#[kani::unwind(10)]
fn hfp_from_bytes_total_short_4_and_long_8_twin_must_fail() {
    let l: [u8; 8] = kani::any();
    let v = Hfp::from_bytes(Precision::Long, &l);
    // False: X'7F……' has characteristic 127.
    assert_ne!(v.characteristic, 0x7F);
}

#[kani::proof]
#[kani::unwind(10)]
fn hfp_to_bytes_from_bytes_round_trip_short_4_and_long_8() {
    let s: [u8; 4] = kani::any();
    assert_eq!(Hfp::from_bytes(Precision::Short, &s).to_bytes().as_slice(), &s);
    let l: [u8; 8] = kani::any();
    assert_eq!(Hfp::from_bytes(Precision::Long, &l).to_bytes().as_slice(), &l);
}

#[kani::proof]
#[kani::unwind(10)]
fn hfp_to_bytes_from_bytes_round_trip_short_4_and_long_8_twin_must_fail() {
    let l: [u8; 8] = kani::any();
    // False for every input: the round trip is exact.
    assert_ne!(Hfp::from_bytes(Precision::Long, &l).to_bytes().as_slice(), &l);
}

#[kani::proof]
#[kani::unwind(10)]
fn hfp_round_and_truncate_to_short_total_on_any_long_8() {
    let l: [u8; 8] = kani::any();
    let v = Hfp::from_bytes(Precision::Long, &l);
    let _ = v.round(Precision::Short);
    let _ = v.truncate(Precision::Short);
}

#[kani::proof]
#[kani::unwind(10)]
fn hfp_round_and_truncate_to_short_total_on_any_long_8_twin_must_fail() {
    let l: [u8; 8] = kani::any();
    let v = Hfp::from_bytes(Precision::Long, &l);
    // False: X'4110000000000000' rounds to short without an exponent overflow.
    assert!(v.round(Precision::Short).is_err());
}

// ---------------------------------------------------------------------------------------------
// Checked helpers returning `Option`: the `None` is the contract, so none may panic.
// ---------------------------------------------------------------------------------------------

fn any_u256() -> U256 {
    U256 { hi: kani::any(), lo: kani::any() }
}

#[kani::proof]
fn u256_checked_mul_add_to_u128_signed_i128_total_any_256_bit() {
    let (a, b) = (any_u256(), any_u256());
    let _ = a.checked_mul(b);
    let _ = a.checked_add(b);
    let _ = a.to_u128();
    let _ = signed_i128(kani::any(), a);
}

#[kani::proof]
fn u256_checked_mul_add_to_u128_signed_i128_total_any_256_bit_twin_must_fail() {
    let (a, b) = (any_u256(), any_u256());
    // False: 1 × 1 has a product.
    assert!(a.checked_mul(b).is_none());
}

#[kani::proof]
#[kani::unwind(10)]
fn hfp_to_scaled_integer_and_to_integer_total_long_8_decimals_0_to_77() {
    let l: [u8; 8] = kani::any();
    let v = Hfp::from_bytes(Precision::Long, &l);
    let decimals: u32 = kani::any();
    // Precondition: `U256::pow10` is "10^0 to 10^77, the powers of ten below 2^256" (wide.rs) and
    // panics above that; `to_scaled_integer` takes `decimals` straight to it.
    kani::assume(decimals <= 77);
    let rounding = if kani::any() { Rounding::TowardZero } else { Rounding::HalfAwayFromZero };
    let _ = v.to_scaled_integer(decimals, rounding);
    let _ = v.to_integer(rounding);
}

#[kani::proof]
#[kani::unwind(10)]
fn hfp_to_scaled_integer_and_to_integer_total_long_8_decimals_0_to_77_twin_must_fail() {
    let l: [u8; 8] = kani::any();
    let v = Hfp::from_bytes(Precision::Long, &l);
    let decimals: u32 = kani::any();
    kani::assume(decimals <= 77);
    // False: X'4110000000000000' is 1.0, and 1 × 10^0 fits.
    assert!(v.to_scaled_integer(decimals, Rounding::TowardZero).is_none());
}

// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 Manuel Baesler and contributors

//! The constant-time and wiping discipline of the secret path (D-200).
//!
//! A branch on a secret and a missing wipe change no result, so no call can
//! observe them. These tests read the source, as those of `crypto-ct` do
//! (D-190): every line that decides or repeats is listed here, and so is
//! every line that wipes. A new line fails the test until somebody has
//! judged it. The tests say nothing about the emitted code.

/// Words that decide or repeat, the adapters that hide one included.
const WORDS: [&str; 16] = [
    "if",
    "else",
    "match",
    "while",
    "loop",
    "for",
    "return",
    "is_true",
    "then",
    "any",
    "all",
    "find",
    "filter",
    "skip",
    "skip_while",
    "take_while",
];

/// The lines of code that decide or repeat, without comments, attributes,
/// headers of implementations, and bounds.
fn decisions(source: &str) -> Vec<&str> {
    code(source)
        .filter(|line| {
            !line.starts_with("impl") && !line.starts_with("for Sec") && !line.starts_with("#[")
        })
        .filter(|line| {
            line.contains("?;")
                || line.contains(".value()")
                || line.contains("&&")
                || line.contains("||")
                || line
                    .split(|c: char| !c.is_alphanumeric() && c != '_')
                    .any(|word| WORDS.contains(&word))
        })
        .collect()
}

/// The lines of code without comments.
fn code(source: &str) -> impl Iterator<Item = &str> {
    source
        .lines()
        .map(str::trim)
        .filter(|line| !line.starts_with("//"))
}

/// The lines of code that index: a bracket after a value. An index that
/// depends on a secret is as observable as a branch.
fn indexes(source: &str) -> Vec<&str> {
    code(source)
        .filter(|line| {
            line.contains(".get(")
                || line.contains(".get_mut(")
                || line.contains(".nth(")
                || line.chars().zip(line.chars().skip(1)).any(|(before, c)| {
                    c == '[' && (before.is_alphanumeric() || ")]_".contains(before))
                })
        })
        .collect()
}

/// How often a line of code equals `wanted`.
fn count(source: &str, wanted: &str) -> usize {
    code(source).filter(|line| *line == wanted).count()
}

#[test]
fn every_decision_of_the_secret_path_is_a_judged_one() {
    assert_eq!(
        decisions(include_str!("../ecdsa.rs")),
        [
            // The outcome of the range check.
            "if !in_range::<S::Order, N, BYTES>(secret).is_true() {",
            "return Err(EcError::InvalidScalar);",
            // The public key.
            "for (slot, byte) in encoded.iter_mut().zip(bytes) {",
            "let public = S::parse(&encoded)?;",
            // The outcome of the verification.
            "self.release(digest, &mut r, &mut s)?;",
            // Five wipes.
            "for secret in [&mut k, &mut d, &mut inverse, &mut product, &mut sum] {",
            // The outcome of the verification.
            "if S::verify(self.public, digest, r, s).is_ok() {",
            "return Ok(());",
        ]
    );
    assert_eq!(
        decisions(include_str!("../nonce.rs")),
        [
            // The refusal of a candidate, argued at `Generator::nonce`.
            "while !in_range::<S::Order, N, BYTES>(self.value.as_bytes()).is_true() {",
            // The number of seed parts.
            "for part in seed {",
        ]
    );
    assert_eq!(
        decisions(include_str!("../complete.rs")),
        [
            // Every bit of the scalar, by position.
            "for byte in scalar {",
            "for shift in (0..8u32).rev() {",
        ]
    );
    assert_eq!(
        decisions(include_str!("../secret.rs")),
        [
            // Limbs, by position.
            "for (slot, reduced) in value.iter_mut().zip(difference) {",
            "for (chunk, limb) in chunks.iter_mut().rev().zip(value) {",
            "for limb in &mut modulus {",
            // The bits of the public exponent.
            "for position in (0..bits).rev() {",
            "if bit_of(exponent, position) == 1 {",
            "for (slot, left) in limbs.iter_mut().zip(a.limbs) {",
        ]
    );
}

/// `Element` and its variable-time operations stay out of the secret path:
/// a detour through the bytes of a secret would compile.
#[test]
fn the_secret_path_names_no_public_element() {
    for source in [
        include_str!("../ecdsa.rs"),
        include_str!("../nonce.rs"),
        include_str!("../complete.rs"),
    ] {
        for line in code(source) {
            assert!(
                line.split(|c: char| !c.is_alphanumeric())
                    .all(|word| word != "Element"),
                "{line}"
            );
        }
    }
}

#[test]
fn the_secret_path_indexes_nothing() {
    for source in [
        include_str!("../ecdsa.rs"),
        include_str!("../nonce.rs"),
        include_str!("../complete.rs"),
        include_str!("../secret.rs"),
    ] {
        assert_eq!(indexes(source), [""; 0]);
    }
    // The introducing byte of the public encoding.
    assert_eq!(
        indexes(include_str!("../p384/ecdh.rs")),
        ["encoded[0] = UNCOMPRESSED;"]
    );
}

/// The product that ends in a branch, `crypto_bignum::montgomery`, has no
/// place among secrets under any name: the crate is named in one line.
#[test]
fn secret_products_are_the_masked_ones() {
    let source = include_str!("../secret.rs");
    let named = |name: &str| {
        code(source)
            .filter(|line| {
                line.split(|c: char| !c.is_alphanumeric() && c != '_')
                    .any(|word| word == name)
            })
            .collect::<Vec<_>>()
    };
    assert_eq!(
        named("montgomery"),
        ["use crate::montgomery::{Element, Params, bit_of, inversion_exponent, limbs_of};"]
    );
    assert_eq!(
        named("crypto_bignum"),
        ["use crypto_bignum::{add_limbs, montgomery_secret, subtract};"]
    );
}

/// The wipe follows the computation, covers its measured depth, and finds
/// the frames of a function that is not inlined.
#[test]
fn the_stack_is_wiped_after_each_secret_computation() {
    let ecdsa = include_str!("../ecdsa.rs");
    let ecdh = include_str!("../p384/ecdh.rs");
    let x25519 = include_str!("../x25519.rs");
    for (source, size, calls) in [
        (
            ecdsa,
            "const STACK: usize = 32 * 1024;",
            &[
                ("key", "Self::derive(secret)", "derive"),
                ("signature", "self.signature_of(digest)", "signature_of"),
            ][..],
        ),
        (
            ecdh,
            "const STACK: usize = 24 * 1024;",
            &[
                ("public", "multiply_generator(secret)", "multiply_generator"),
                ("shared", "multiply_peer(secret, peer)", "multiply_peer"),
            ][..],
        ),
        (
            x25519,
            "const STACK: usize = 16 * 1024;",
            &[
                ("public", "ladder(scalar, &base)", "ladder"),
                ("shared", "multiply_peer(scalar, point)", "multiply_peer"),
            ][..],
        ),
    ] {
        assert_eq!(count(source, size), 1, "{size}");
        assert_eq!(count(source, "wipe_stack::<STACK>();"), calls.len());
        let lines = code(source).collect::<Vec<_>>().join("\n");
        for (name, call, function) in calls {
            let wiped = format!("let {name} = {call};\nwipe_stack::<STACK>();\n{name}\n}}");
            assert!(lines.contains(&wiped), "{call}");
            let kept = format!("#[inline(never)]\nfn {function}(");
            assert!(lines.contains(&kept), "{function}");
        }
    }
}

#[test]
fn every_secret_of_a_signature_is_wiped() {
    let ecdsa = include_str!("../ecdsa.rs");
    for (line, times) in [
        ("point.clear();", 2),
        (
            "for secret in [&mut k, &mut d, &mut inverse, &mut product, &mut sum] {",
            1,
        ),
        ("secret.clear();", 1),
        ("wipe(r);", 1),
        ("wipe(s);", 1),
    ] {
        assert_eq!(count(ecdsa, line), times, "{line}");
    }
    assert_eq!(count(include_str!("../p384/ecdh.rs"), "point.clear();"), 2);
    assert_eq!(count(include_str!("../nonce.rs"), "scalar.clear();"), 1);
    assert_eq!(count(include_str!("../nonce.rs"), "wipe(&mut bytes);"), 1);
    assert_eq!(count(include_str!("../complete.rs"), "sum.clear();"), 1);
    assert_eq!(count(include_str!("../complete.rs"), "inverse.clear();"), 1);
    assert_eq!(
        count(include_str!("../secret.rs"), "wipe_u64(&mut self.limbs);"),
        1
    );
}

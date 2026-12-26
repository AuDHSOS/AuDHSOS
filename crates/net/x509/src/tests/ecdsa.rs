// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 Manuel Baesler and contributors

//! The encoder of `ECDSA-Sig-Value` against the rules of DER and against
//! the strict reader.

use audhsos_der::Reader;
use crypto_ec::{p256, p384};

use crate::algorithm::{SignatureAlgorithm, SubjectPublicKey};
use crate::ecdsa::{MAX_P256_SIGNATURE, MAX_P384_SIGNATURE, encode_signature};
use crate::error::X509Error;

/// The encoding of `r` and `s`.
fn encoded(r: &[u8], s: &[u8]) -> Vec<u8> {
    let mut out = [0xAAu8; MAX_P384_SIGNATURE];
    let length = encode_signature(r, s, &mut out).expect("the encoding fits");
    assert!(
        out[length..].iter().all(|byte| *byte == 0xAA),
        "bytes behind the encoding stay"
    );
    out[..length].to_vec()
}

/// `value` as thirty-two bytes.
fn small(value: u8) -> [u8; 32] {
    let mut bytes = [0u8; 32];
    bytes[31] = value;
    bytes
}

#[test]
fn an_integer_is_as_short_as_der_demands() {
    // One digit; a set high bit takes a zero byte in front; zero is one
    // zero byte; an empty value is zero.
    assert_eq!(
        encoded(&small(1), &small(0x7F)),
        [0x30, 6, 2, 1, 0x01, 2, 1, 0x7F]
    );
    assert_eq!(
        encoded(&small(0x80), &small(0xFF)),
        [0x30, 8, 2, 2, 0x00, 0x80, 2, 2, 0x00, 0xFF]
    );
    assert_eq!(encoded(&[0u8; 32], &[]), [0x30, 6, 2, 1, 0, 2, 1, 0]);

    // The high bit of an inner byte decides nothing.
    let mut inner = small(0x80);
    inner[30] = 0x01;
    assert_eq!(
        encoded(&inner, &small(1)),
        [0x30, 7, 2, 2, 0x01, 0x80, 2, 1, 0x01]
    );
}

#[test]
fn the_longest_signatures_have_the_stated_lengths() {
    assert_eq!(encoded(&[0xFF; 32], &[0xFF; 32]).len(), MAX_P256_SIGNATURE);
    assert_eq!(encoded(&[0xFF; 48], &[0xFF; 48]).len(), MAX_P384_SIGNATURE);
    let encoding = encoded(&[0x7F; 32], &[0x80; 32]);
    assert_eq!(encoding.len(), MAX_P256_SIGNATURE - 1);
    assert_eq!(encoding[..4], [0x30, 69, 0x02, 32]);
    assert_eq!(encoding[36..39], [0x02, 33, 0x00]);
    let encoding = encoded(&[0x7F; 48], &[0x80; 48]);
    assert_eq!(encoding.len(), MAX_P384_SIGNATURE - 1);
    assert_eq!(encoding[..4], [0x30, 101, 0x02, 48]);
    assert_eq!(encoding[52..55], [0x02, 49, 0x00]);
}

#[test]
fn the_strict_reader_reads_what_the_encoder_writes() {
    for (r, s) in [
        (small(1), small(0x80)),
        ([0x80; 32], [0x7F; 32]),
        ([0xFF; 32], small(0xFF)),
    ] {
        let encoding = encoded(&r, &s);
        let mut outer = Reader::new(&encoding);
        let mut pair = outer.read_sequence().expect("a sequence");
        for value in [r, s] {
            let digits = pair.read_integer().expect("a minimal integer");
            let mut bytes = [0u8; 32];
            bytes[32 - digits.len()..].copy_from_slice(digits);
            assert_eq!(bytes, value);
        }
        assert_eq!(pair.finish(), Ok(()));
        assert_eq!(outer.finish(), Ok(()));
    }
}

#[test]
fn a_short_buffer_and_a_wide_integer_are_refused() {
    let mut exact = [0u8; 8];
    assert_eq!(encode_signature(&small(1), &small(2), &mut exact), Ok(8));
    let mut short = [0xAAu8; 7];
    assert_eq!(
        encode_signature(&small(1), &small(2), &mut short),
        Err(X509Error::BufferTooSmall)
    );
    assert_eq!(short, [0xAA; 7], "a refusal writes nothing");

    let mut out = [0u8; 300];
    // 2 + 61 and 2 + 62 bytes are 127, the last length of the short form.
    assert_eq!(
        encode_signature(&[0x01; 61], &[0x01; 62], &mut out),
        Ok(129)
    );
    assert_eq!(
        encode_signature(&[0x01; 62], &[0x01; 62], &mut out),
        Err(X509Error::BadSignature)
    );
    assert_eq!(
        encode_signature(&[0x01; 128], &small(1), &mut out),
        Err(X509Error::BadSignature)
    );
    assert_eq!(
        encode_signature(&small(1), &[0x01; 300], &mut out),
        Err(X509Error::BadSignature)
    );
}

/// What a TLS 1.3 server does with a key of its own: sign the content of
/// RFC 8446, section 4.4.3, encode, and have the verifier of the client
/// accept it. The two suites are `ecdsa_secp256r1_sha256` and
/// `ecdsa_secp384r1_sha384` of section 4.2.3.
#[test]
fn a_signed_certificate_verify_passes_the_verifier() {
    let content = [
        [0x20u8; 64].as_slice(),
        b"TLS 1.3, server CertificateVerify",
        &[0x00],
        &[0x01; 48],
    ]
    .concat();
    let short = p256::PrivateKey::new(&[7; 32]).expect("the secret is in range");
    let wide = p384::PrivateKey::new(&[7; 48]).expect("the secret is in range");
    let (r, s) = short.sign(&content).expect("the signature verifies");
    let short_signature = encoded(&r, &s);
    let (r, s) = wide.sign(&content).expect("the signature verifies");
    let wide_signature = encoded(&r, &s);

    for (public, algorithm, signature) in [
        (
            SubjectPublicKey::EcdsaP256(short.public_key()),
            SignatureAlgorithm::EcdsaSha256,
            short_signature,
        ),
        (
            SubjectPublicKey::EcdsaP384(wide.public_key()),
            SignatureAlgorithm::EcdsaSha384,
            wide_signature,
        ),
    ] {
        assert_eq!(public.verify(algorithm, &content, &signature), Ok(()));
        assert_eq!(
            public.verify(algorithm, b"other", &signature),
            Err(X509Error::SignatureFailed)
        );
    }
}

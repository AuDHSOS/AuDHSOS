// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 Manuel Baesler and contributors

//! ECDH over P-384, the group `secp384r1` of the TLS 1.3 key exchange
//! (D-199).
//!
//! The private value is secret: it reaches only [`mod@crate::complete`]
//! and the `_secret` field operations. The peer's public value is on the
//! wire and is checked with [`PublicKey::from_sec1`], as RFC 8446, section
//! 4.2.8.2 requires. The shared secret is the `x` coordinate of the product,
//! RFC 8446, section 7.4.2. RFC 5903, section 8.2 holds the test vectors.

use crypto_bignum::is_less;
use crypto_ct::Choice;

use crate::complete;
use crate::error::EcError;
use crate::montgomery::Params;
use crate::p384::field::{LIMBS, Order};
use crate::p384::point::P384;
use crate::p384::{PUBLIC_LEN, PublicKey, SCALAR_LEN, UNCOMPRESSED};

/// Bytes of a private value.
pub const SECRET_LEN: usize = SCALAR_LEN;
/// Bytes of a shared secret.
pub const SHARED_LEN: usize = SCALAR_LEN;

/// A point of P-384 for a secret scalar.
type Point = complete::Point<P384, LIMBS, SCALAR_LEN>;

/// The public value of `secret`, as the uncompressed encoding of SEC 1.
///
/// # Errors
///
/// [`EcError::InvalidScalar`] when `secret` is zero or not below the group
/// order. The result reveals only that, so a caller draws a new value and
/// tries again.
pub fn public_key(secret: &[u8; SECRET_LEN]) -> Result<[u8; PUBLIC_LEN], EcError> {
    check_secret(secret)?;
    let (x, y, identity) = Point::generator().mul_secret(secret).to_affine_secret();
    if identity.is_true() {
        return Err(EcError::InvalidScalar);
    }

    let mut encoded = [0u8; PUBLIC_LEN];
    encoded[0] = UNCOMPRESSED;
    for (slot, byte) in encoded.iter_mut().skip(1).zip(x.to_bytes_secret()) {
        *slot = byte;
    }
    for (slot, byte) in encoded
        .iter_mut()
        .skip(1 + SCALAR_LEN)
        .zip(y.to_bytes_secret())
    {
        *slot = byte;
    }
    Ok(encoded)
}

/// The shared secret of `secret` and the peer's public value `peer`.
///
/// # Errors
///
/// [`EcError::InvalidScalar`] as for [`public_key`];
/// [`EcError::InvalidPoint`] when `peer` is not an uncompressed point of
/// the curve.
pub fn shared_secret(secret: &[u8; SECRET_LEN], peer: &[u8]) -> Result<[u8; SHARED_LEN], EcError> {
    check_secret(secret)?;
    let (peer_x, peer_y) = PublicKey::from_sec1(peer)?
        .point
        .to_affine()
        .ok_or(EcError::InvalidPoint)?;
    let (x, _, identity) = Point::from_checked_affine(peer_x, peer_y)
        .mul_secret(secret)
        .to_affine_secret();
    // The group has prime order and the scalar is below it, so a valid
    // peer never yields the neutral element.
    if identity.is_true() {
        return Err(EcError::InvalidPoint);
    }
    Ok(x.to_bytes_secret())
}

/// Whether `secret` lies in `[1, n - 1]`, with `n` the group order. The
/// comparison and the zero test have no branch; only the outcome is
/// visible.
fn check_secret(secret: &[u8; SECRET_LEN]) -> Result<(), EcError> {
    let (chunks, _) = secret.as_chunks::<8>();
    let mut limbs = [0u64; LIMBS];
    for (slot, chunk) in limbs.iter_mut().zip(chunks.iter().rev()) {
        *slot = u64::from_be_bytes(*chunk);
    }
    let combined = limbs
        .iter()
        .fold(0u64, |accumulator, limb| accumulator | limb);
    let below = is_less(&limbs, &Order::MODULUS);
    let zero = Choice::is_zero_u64(combined);
    if !below || zero.is_true() {
        return Err(EcError::InvalidScalar);
    }
    Ok(())
}

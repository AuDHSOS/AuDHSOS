// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 Manuel Baesler and contributors

//! ECDH over P-384, the group `secp384r1` of the TLS 1.3 key exchange
//! (D-199).
//!
//! The private value is secret: it reaches only [`mod@crate::complete`]
//! and [`crate::secret::SecretElement`]. The peer's public value is on the
//! wire and is checked with [`PublicKey::from_sec1`], as RFC 8446, section
//! 4.2.8.2 requires. The shared secret is the `x` coordinate of the product,
//! RFC 8446, section 7.4.2. RFC 5903, section 8.2 holds the test vectors.

use crypto_ct::wipe_stack;

use crate::complete;
use crate::error::EcError;
use crate::nonce::in_range;
use crate::p384::field::{LIMBS, Order};
use crate::p384::point::P384;
use crate::p384::{PUBLIC_LEN, PublicKey, SCALAR_LEN, UNCOMPRESSED};

/// Bytes of a private value.
pub const SECRET_LEN: usize = SCALAR_LEN;
/// Bytes of a shared secret.
pub const SHARED_LEN: usize = SCALAR_LEN;

/// Bytes of stack [`public_key`] and [`shared_secret`] overwrite after the
/// secret computation.
///
/// Measured depth of that computation with every callee, on `AArch64` and
/// x86-64: at most 3.0 KB optimized and 15.5 KB not optimized. The size
/// differs from the one of `ecdsa` on purpose: with one size both share the
/// instance of [`wipe_stack`] compiled into this crate, and the compiler
/// then copied a new private key once more in the caller's frame.
const STACK: usize = 24 * 1024;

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
    let public = multiply_generator(secret);
    wipe_stack::<STACK>();
    public
}

/// The body of [`public_key`]. Kept out of line, so that its frames lie
/// where [`wipe_stack`] writes.
#[inline(never)]
fn multiply_generator(secret: &[u8; SECRET_LEN]) -> Result<[u8; PUBLIC_LEN], EcError> {
    check_secret(secret)?;
    let mut point = Point::generator().mul_secret(secret);
    let (x, y, identity) = point.to_affine_secret();
    point.clear();
    if identity.is_true() {
        return Err(EcError::InvalidScalar);
    }

    let mut encoded = [0u8; PUBLIC_LEN];
    encoded[0] = UNCOMPRESSED;
    for (slot, byte) in encoded.iter_mut().skip(1).zip(x.to_bytes()) {
        *slot = byte;
    }
    for (slot, byte) in encoded.iter_mut().skip(1 + SCALAR_LEN).zip(y.to_bytes()) {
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
    let shared = multiply_peer(secret, peer);
    wipe_stack::<STACK>();
    shared
}

/// The body of [`shared_secret`], out of line as [`multiply_generator`].
#[inline(never)]
fn multiply_peer(secret: &[u8; SECRET_LEN], peer: &[u8]) -> Result<[u8; SHARED_LEN], EcError> {
    check_secret(secret)?;
    let (peer_x, peer_y) = PublicKey::from_sec1(peer)?
        .point
        .to_affine()
        .ok_or(EcError::InvalidPoint)?;
    let mut point = Point::from_checked_affine(peer_x.into(), peer_y.into()).mul_secret(secret);
    let (mut x, mut y, identity) = point.to_affine_secret();
    point.clear();
    y.clear();
    // The group has prime order and the scalar is below it, so a valid
    // peer never yields the neutral element.
    if identity.is_true() {
        return Err(EcError::InvalidPoint);
    }
    let shared = x.to_bytes();
    x.clear();
    Ok(shared)
}

/// Whether `secret` lies in `[1, n - 1]`, with `n` the group order. The
/// comparison and the zero test have no branch; only the outcome is
/// visible.
fn check_secret(secret: &[u8; SECRET_LEN]) -> Result<(), EcError> {
    if in_range::<Order, LIMBS, SECRET_LEN>(secret).is_true() {
        Ok(())
    } else {
        Err(EcError::InvalidScalar)
    }
}

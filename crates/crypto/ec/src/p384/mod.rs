// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 Manuel Baesler and contributors

//! ECDSA over P-384, in the shape certificates use it.
//!
//! The same interface as [`mod@crate::p256`], one curve up: the signature
//! arrives as two integers and the DER that carries them is the business
//! of the certificate parser, the public key arrives as the uncompressed
//! point encoding of SEC 1.
//!
//! What this curve is for: a chain that ends at a P-384 root. Google Trust
//! Services issues from a P-256 intermediate under `GTS Root R4`, whose
//! key is P-384, and without this module a path check stops one
//! certificate short of the anchor.
//!
//! Verification handles public values only. Signing is [`PrivateKey`] and
//! the key exchange [`mod@ecdh`]; their scalars are secret and their
//! arithmetic is [`mod@crate::complete`] and the operations of
//! [`crate::secret::SecretElement`] (D-199, D-200).

pub mod ecdh;
pub mod field;
pub mod point;

use crypto_hash::Sha384;
use field::{Element, LIMBS, Order};
use point::{P384, Point};

use crate::ecdsa::{self, Suite};
use crate::error::EcError;

/// Bytes of an uncompressed public key.
pub const PUBLIC_LEN: usize = 97;
/// Bytes of a signature component.
pub const SCALAR_LEN: usize = 48;

/// The byte that introduces an uncompressed point.
const UNCOMPRESSED: u8 = 0x04;

/// An element of the scalar field.
type Scalar = Element<Order>;

/// A public key: a point of the curve that is not the neutral element.
#[derive(Clone, Copy, Debug)]
pub struct PublicKey {
    /// The point.
    point: Point,
}

impl PublicKey {
    /// The key the uncompressed encoding holds.
    ///
    /// # Errors
    ///
    /// [`EcError::InvalidPoint`] when the encoding is not ninety-seven
    /// bytes introduced by `0x04`, when a coordinate is at or above the
    /// field prime, or when the point is not on the curve. Compressed
    /// encodings are refused as well: certificates for this curve carry
    /// the uncompressed form, and a path nothing exercises is a path
    /// nobody checks.
    pub fn from_sec1(bytes: &[u8]) -> Result<PublicKey, EcError> {
        let encoded: &[u8; PUBLIC_LEN] = bytes.try_into().map_err(|_| EcError::InvalidPoint)?;
        if encoded[0] != UNCOMPRESSED {
            return Err(EcError::InvalidPoint);
        }

        let (_, coordinates) = encoded.split_at(1);
        let (x_bytes, y_bytes) = coordinates.split_at(SCALAR_LEN);
        let mut x = [0u8; SCALAR_LEN];
        let mut y = [0u8; SCALAR_LEN];
        for (slot, byte) in x.iter_mut().zip(x_bytes) {
            *slot = *byte;
        }
        for (slot, byte) in y.iter_mut().zip(y_bytes) {
            *slot = *byte;
        }

        let x = Element::from_canonical(&x).ok_or(EcError::InvalidPoint)?;
        let y = Element::from_canonical(&y).ok_or(EcError::InvalidPoint)?;
        let point = Point::from_affine(x, y).ok_or(EcError::InvalidPoint)?;
        Ok(PublicKey { point })
    }

    /// Whether `(r, s)` is a signature of `digest` under this key.
    ///
    /// `digest` is the output of the hash the signature algorithm names.
    /// Only its leftmost bytes are used, as many as the group order is
    /// wide, which is what makes SHA-256 usable with this curve.
    ///
    /// # Errors
    ///
    /// [`EcError::InvalidScalar`] when `r` or `s` is zero or not below the
    /// group order; [`EcError::BadSignature`] when the equation does not
    /// hold.
    #[expect(
        clippy::many_single_char_names,
        reason = "the signature components are named as in the standard"
    )]
    pub fn verify(
        self,
        digest: &[u8],
        r: &[u8; SCALAR_LEN],
        s: &[u8; SCALAR_LEN],
    ) -> Result<(), EcError> {
        let r_value = Scalar::from_canonical(r).ok_or(EcError::InvalidScalar)?;
        let s_value = Scalar::from_canonical(s).ok_or(EcError::InvalidScalar)?;
        if r_value.is_zero() || s_value.is_zero() {
            return Err(EcError::InvalidScalar);
        }

        let e = scalar_of_digest(digest);
        let w = s_value.invert();
        let u1 = e.mul(w);
        let u2 = r_value.mul(w);

        let combined = Point::generator().mul_add(&u1.to_bytes(), self.point, &u2.to_bytes());
        let (x, _) = combined.to_affine().ok_or(EcError::BadSignature)?;

        if Scalar::from_bytes_reduced(&x.to_bytes()) == r_value {
            Ok(())
        } else {
            Err(EcError::BadSignature)
        }
    }
}

/// The scalar a digest stands for: its leftmost forty-eight bytes,
/// reduced. A shorter digest keeps its value, which is what the leading
/// zeros do.
fn scalar_of_digest(digest: &[u8]) -> Scalar {
    let mut bytes = [0u8; SCALAR_LEN];
    let taken = digest.len().min(SCALAR_LEN);
    let (leftmost, _) = digest.split_at(taken);
    let start = SCALAR_LEN.saturating_sub(taken);
    for (slot, byte) in bytes.iter_mut().skip(start).zip(leftmost) {
        *slot = *byte;
    }
    Scalar::from_bytes_reduced(&bytes)
}

impl ecdsa::sealed::Sealed for P384 {}

/// P-384 with SHA-384: the TLS signature scheme `ecdsa_secp384r1_sha384`.
impl Suite<LIMBS, SCALAR_LEN> for P384 {
    type Order = Order;
    type Hash = Sha384;
    type PublicKey = PublicKey;

    fn parse(encoded: &[u8]) -> Result<PublicKey, EcError> {
        PublicKey::from_sec1(encoded)
    }

    fn verify(
        key: PublicKey,
        digest: &[u8; SCALAR_LEN],
        r: &[u8; SCALAR_LEN],
        s: &[u8; SCALAR_LEN],
    ) -> Result<(), EcError> {
        key.verify(digest, r, s)
    }
}

/// A private key of ECDSA over P-384 with SHA-384.
pub type PrivateKey = ecdsa::PrivateKey<P384, LIMBS, SCALAR_LEN, PUBLIC_LEN>;

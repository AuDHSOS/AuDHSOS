// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 Manuel Baesler and contributors

//! The private key of ECDSA and the signature it makes (D-200): FIPS
//! 186-5, section 6.4.1, with the nonce of RFC 6979, section 3.2.
//!
//! One implementation serves the two suites a TLS 1.3 server signs with,
//! [`crate::p256::PrivateKey`] and [`crate::p384::PrivateKey`]. A
//! [`Suite`] binds the curve to its hash, as the signature schemes of RFC
//! 8446, section 4.2.3 do.
//!
//! Secret are the key `d`, the nonce `k`, its inverse, `r * d`,
//! `e + r * d`, and the projective coordinates of `k * G`. No branch and
//! no memory index depends on one of them. Three outcomes are observable:
//! whether [`PrivateKey::new`] accepts its argument, how many candidates
//! the derivation of `k` refuses, and whether the finished signature
//! verifies.

use crypto_ct::{Secret, wipe, wipe_stack};
use crypto_hash::Hash;

use crate::complete::Point;
use crate::error::EcError;
use crate::jacobian::Curve;
use crate::montgomery::Params;
use crate::nonce::{Generator, in_range};
use crate::secret::SecretElement;

/// The byte that introduces an uncompressed point.
const UNCOMPRESSED: u8 = 0x04;

/// Bytes of stack [`PrivateKey::new`] and [`PrivateKey::sign`] overwrite
/// after the secret computation.
///
/// Measured depth of that computation with every callee, over both curves:
///
/// | Build | `AArch64` | x86-64 |
/// |-------|-----------|--------|
/// | optimized, without, thin, and fat LTO | 6.1 KB | 5.3 KB |
/// | not optimized | 18.5 KB | 17.6 KB |
///
/// The size covers the unoptimized build with three quarters to spare.
const STACK: usize = 32 * 1024;

/// The two components `r` and `s`, big-endian.
pub type Signature<const BYTES: usize> = ([u8; BYTES], [u8; BYTES]);

/// A curve with the hash it signs with and the key that verifies.
///
/// `BYTES` is the width of a scalar, of a coordinate, and of the digest.
/// The trait is sealed: P-256 and P-384 implement it and no other crate
/// can, because the release of a signature rests on [`Suite::verify`].
///
/// ```compile_fail,E0277
/// use crypto_ec::{ecdsa::Suite, jacobian::Curve, p256, EcError};
/// #[derive(Clone, Copy)]
/// struct Lenient;
/// impl Curve<4> for Lenient {
///     type Field = p256::field::Prime;
///     const B: [u64; 4] = p256::point::P256::B;
///     const GENERATOR_X: [u64; 4] = p256::point::P256::GENERATOR_X;
///     const GENERATOR_Y: [u64; 4] = p256::point::P256::GENERATOR_Y;
/// }
/// impl Suite<4, 32> for Lenient {
///     type Order = p256::field::Order;
///     type Hash = crypto_hash::Sha256;
///     type PublicKey = ();
///     fn parse(_: &[u8]) -> Result<(), EcError> {
///         Ok(())
///     }
///     fn verify(_: (), _: &[u8; 32], _: &[u8; 32], _: &[u8; 32]) -> Result<(), EcError> {
///         Ok(())
///     }
/// }
/// ```
pub trait Suite<const N: usize, const BYTES: usize>: Curve<N> + sealed::Sealed {
    /// The order of the group.
    type Order: Params<N>;
    /// The hash of the message and of the nonce derivation.
    type Hash: Hash<Output = [u8; BYTES]>;
    /// The public key.
    type PublicKey: Copy;

    /// The public key an uncompressed encoding holds.
    ///
    /// # Errors
    ///
    /// [`EcError::InvalidPoint`] when the encoding is not a point.
    fn parse(encoded: &[u8]) -> Result<Self::PublicKey, EcError>;

    /// Whether `(r, s)` is a signature of `digest` under `key`.
    ///
    /// # Errors
    ///
    /// [`EcError::InvalidScalar`] and [`EcError::BadSignature`].
    fn verify(
        key: Self::PublicKey,
        digest: &[u8; BYTES],
        r: &[u8; BYTES],
        s: &[u8; BYTES],
    ) -> Result<(), EcError>;
}

/// The seal of [`Suite`].
pub(crate) mod sealed {
    /// Implemented by the two suites of this crate.
    pub trait Sealed {}
}

/// A secret element of the scalar field of `S`.
type Scalar<S, const N: usize, const BYTES: usize> =
    SecretElement<<S as Suite<N, BYTES>>::Order, N, BYTES>;

/// A private key of ECDSA over the suite `S`. `PUBLIC` is the length of
/// the uncompressed public key, `2 * BYTES + 1`; another value does not
/// compile.
///
/// `Drop` wipes the scalar. The type carries no `Clone`, no `Debug` and no
/// `PartialEq`, so the scalar reaches no formatter and is compared by
/// nobody. Moving the key copies its bytes and leaves the old ones: the
/// caller that moves a key, or returns it from a function, leaves the
/// scalar in the memory it moved from. `new` and `sign` need 32 KiB of free
/// stack, which they overwrite.
///
/// ```compile_fail,E0308
/// use crypto_ec::p256::PrivateKey;
/// fn copied(key: &PrivateKey) -> PrivateKey {
///     key.clone()
/// }
/// ```
///
/// ```compile_fail,E0277
/// use crypto_ec::p256::PrivateKey;
/// fn printed(key: &PrivateKey) {
///     let _ = format!("{key:?}");
/// }
/// ```
///
/// ```compile_fail,E0369
/// use crypto_ec::p384::PrivateKey;
/// fn compared(a: &PrivateKey, b: &PrivateKey) -> bool {
///     *a == *b
/// }
/// ```
pub struct PrivateKey<S: Suite<N, BYTES>, const N: usize, const BYTES: usize, const PUBLIC: usize> {
    /// The scalar `d`, big-endian. [`Secret`] wipes it on drop.
    secret: Secret<BYTES>,
    /// The public key, as the uncompressed encoding of SEC 1.
    encoded: [u8; PUBLIC],
    /// The public key, for the check of every signature.
    public: S::PublicKey,
}

impl<S: Suite<N, BYTES>, const N: usize, const BYTES: usize, const PUBLIC: usize>
    PrivateKey<S, N, BYTES, PUBLIC>
{
    /// The encoding is the introducing byte and two coordinates.
    const PUBLIC_HOLDS_TWO_COORDINATES: () =
        assert!(PUBLIC == BYTES.wrapping_mul(2).wrapping_add(1));

    /// The key of the big-endian scalar `secret`. The caller wipes its own
    /// copy. The stack the derivation used is overwritten before the key is
    /// returned.
    ///
    /// # Errors
    ///
    /// [`EcError::InvalidScalar`] when the scalar is zero or not below the
    /// group order; [`EcError::InvalidPoint`] when the derived public key
    /// is not on the curve, which only a fault produces.
    pub fn new(secret: &[u8; BYTES]) -> Result<PrivateKey<S, N, BYTES, PUBLIC>, EcError> {
        let key = Self::derive(secret);
        wipe_stack::<STACK>();
        key
    }

    /// The key of `secret`. Kept out of line, so that its frames lie where
    /// [`wipe_stack`] writes.
    #[inline(never)]
    fn derive(secret: &[u8; BYTES]) -> Result<PrivateKey<S, N, BYTES, PUBLIC>, EcError> {
        let () = Self::PUBLIC_HOLDS_TWO_COORDINATES;
        if !in_range::<S::Order, N, BYTES>(secret).is_true() {
            return Err(EcError::InvalidScalar);
        }
        let mut point = Point::<S, N, BYTES>::generator().mul_secret(secret);
        let (x, y, _) = point.to_affine_secret();
        point.clear();

        let mut encoded = [0u8; PUBLIC];
        let bytes = [UNCOMPRESSED]
            .into_iter()
            .chain(x.to_bytes())
            .chain(y.to_bytes());
        for (slot, byte) in encoded.iter_mut().zip(bytes) {
            *slot = byte;
        }
        let public = S::parse(&encoded)?;
        Ok(PrivateKey {
            secret: Secret::new(*secret),
            encoded,
            public,
        })
    }

    /// The public key, as the uncompressed encoding of SEC 1.
    #[must_use]
    pub const fn public_key(&self) -> &[u8; PUBLIC] {
        &self.encoded
    }

    /// The signature of `message`, hashed with the hash of the suite.
    ///
    /// The nonce is derived from the key and the digest, so the same key
    /// and message give the same signature. `s` is not normalized to the
    /// lower half of the range: neither FIPS 186-5 nor RFC 8446 asks for
    /// that.
    ///
    /// The signature is verified under the public key before it is
    /// returned, so a fault in the computation yields an error and not a
    /// wrong signature, from which the key could be computed. The same
    /// check refuses `r = 0` and `s = 0`, as step 11 of FIPS 186-5,
    /// section 6.4.1 requires of a derived nonce.
    ///
    /// # Errors
    ///
    /// [`EcError::BadSignature`] when the signature does not verify.
    pub fn sign(&self, message: &[u8]) -> Result<Signature<BYTES>, EcError> {
        self.wiped_signature(&S::Hash::digest(message))
    }

    /// The signature of `digest`, for test certificates that pair a curve
    /// with another hash. A product build has [`PrivateKey::sign`] alone,
    /// so the suite and not the caller names the hash.
    ///
    /// # Errors
    ///
    /// As for [`PrivateKey::sign`].
    #[cfg(any(test, feature = "test-signing"))]
    pub fn sign_digest(&self, digest: &[u8; BYTES]) -> Result<Signature<BYTES>, EcError> {
        self.wiped_signature(digest)
    }

    /// [`PrivateKey::signature_of`], and then its stack overwritten, for a
    /// signature and for a refusal: step 10 of FIPS 186-5, section 6.4.1
    /// destroys `k` and its inverse, whose copies outlive the variables.
    fn wiped_signature(&self, digest: &[u8; BYTES]) -> Result<Signature<BYTES>, EcError> {
        let signature = self.signature_of(digest);
        wipe_stack::<STACK>();
        signature
    }

    /// The steps of FIPS 186-5, section 6.4.1 after the hash. Kept out of
    /// line, so that its frames lie where [`wipe_stack`] writes.
    #[inline(never)]
    fn signature_of(&self, digest: &[u8; BYTES]) -> Result<Signature<BYTES>, EcError> {
        let (e, _) = Scalar::<S, N, BYTES>::from_bytes(digest);
        let mut generator = Generator::<S, N, BYTES>::new(self.secret.as_bytes(), &e.to_bytes());
        let (mut r, mut s) = self.components(generator.nonce(), e);
        self.release(digest, &mut r, &mut s)?;
        Ok((r, s))
    }

    /// Steps 4 to 10: `r` and `s` for the nonce `nonce` and the digest `e`.
    #[expect(
        clippy::many_single_char_names,
        reason = "the signature components are named as in the standard"
    )]
    fn components(&self, nonce: &Secret<BYTES>, e: Scalar<S, N, BYTES>) -> Signature<BYTES> {
        let mut point = Point::<S, N, BYTES>::generator().mul_secret(nonce.as_bytes());
        let (x, _, _) = point.to_affine_secret();
        point.clear();
        let (r, _) = Scalar::<S, N, BYTES>::from_bytes(&x.to_bytes());

        let (mut k, _) = Scalar::<S, N, BYTES>::from_bytes(nonce.as_bytes());
        let (mut d, _) = Scalar::<S, N, BYTES>::from_bytes(self.secret.as_bytes());
        let mut inverse = k.invert();
        let mut product = r.mul(d);
        let mut sum = e.add(product);
        let s = inverse.mul(sum);
        for secret in [&mut k, &mut d, &mut inverse, &mut product, &mut sum] {
            secret.clear();
        }
        (r.to_bytes(), s.to_bytes())
    }

    /// Accepts `(r, s)` when it verifies for `digest`; otherwise wipes both,
    /// because a wrong signature can carry the key.
    pub(crate) fn release(
        &self,
        digest: &[u8; BYTES],
        r: &mut [u8; BYTES],
        s: &mut [u8; BYTES],
    ) -> Result<(), EcError> {
        if S::verify(self.public, digest, r, s).is_ok() {
            return Ok(());
        }
        wipe(r);
        wipe(s);
        Err(EcError::BadSignature)
    }
}

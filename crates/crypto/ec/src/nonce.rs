// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 Manuel Baesler and contributors

//! The nonce of an ECDSA signature: RFC 6979, section 3.2, which FIPS
//! 186-5 repeats as appendix A.3.3.
//!
//! In both suites of [`mod@crate::ecdsa`] the hash and the group order have
//! the same width, so one HMAC output is one candidate and no bit is cut
//! off.

use core::marker::PhantomData;

use crypto_ct::{Choice, Secret, wipe};
use crypto_hash::Hmac;

use crate::ecdsa::Suite;
use crate::montgomery::Params;
use crate::secret::SecretElement;

/// The state of the generator, `K` and `V` of the RFC. Both are secret:
/// the accepted `V` is the nonce.
pub(crate) struct Generator<S: Suite<N, BYTES>, const N: usize, const BYTES: usize> {
    /// `K`.
    key: Secret<BYTES>,
    /// `V`.
    value: Secret<BYTES>,
    /// The suite, which names the hash and the order.
    marker: PhantomData<S>,
}

impl<S: Suite<N, BYTES>, const N: usize, const BYTES: usize> Generator<S, N, BYTES> {
    /// Steps b to g, for the private key `secret` and `digest`, the digest
    /// reduced modulo the order (`bits2octets`).
    pub(crate) fn new(secret: &[u8; BYTES], digest: &[u8; BYTES]) -> Generator<S, N, BYTES> {
        let mut generator = Generator {
            key: Secret::zero(),
            value: Secret::new([0x01; BYTES]),
            marker: PhantomData,
        };
        generator.update(0x00, &[secret, digest]);
        generator.update(0x01, &[secret, digest]);
        generator
    }

    /// Step h: the first candidate in `[1, n - 1]`.
    ///
    /// The number of rounds is observable. It tells that a candidate was
    /// refused and nothing about the accepted one: `K` is replaced after a
    /// refusal, so the next candidate is an independent output of HMAC, and
    /// that it lies in the range is known of every nonce. A candidate is
    /// refused at a rate of `2^-32` for P-256 and `2^-194` for P-384.
    pub(crate) fn nonce(&mut self) -> &Secret<BYTES> {
        self.advance();
        while !in_range::<S::Order, N, BYTES>(self.value.as_bytes()).is_true() {
            self.update(0x00, &[]);
            self.advance();
        }
        &self.value
    }

    /// `K = HMAC_K(V || separator || seed)`, then `V = HMAC_K(V)`.
    fn update(&mut self, separator: u8, seed: &[&[u8; BYTES]]) {
        let mut mac = Hmac::<S::Hash>::new(self.key.as_bytes());
        mac.update(self.value.as_bytes());
        mac.update(&[separator]);
        for part in seed {
            mac.update(*part);
        }
        replace(&mut self.key, mac.finish());
        self.advance();
    }

    /// `V = HMAC_K(V)`.
    fn advance(&mut self) {
        let next = Hmac::<S::Hash>::tag(self.key.as_bytes(), self.value.as_bytes());
        replace(&mut self.value, next);
    }
}

/// Whether the big-endian `bytes` encode a value in `[1, n - 1]`, with `n`
/// the modulus `P`, without a branch on them.
pub(crate) fn in_range<P: Params<N>, const N: usize, const BYTES: usize>(
    bytes: &[u8; BYTES],
) -> Choice {
    let (mut scalar, below) = SecretElement::<P, N, BYTES>::from_bytes(bytes);
    let zero = scalar.is_zero();
    scalar.clear();
    below & !zero
}

/// Writes `bytes` over `slot` and wipes the array they came in.
fn replace<const BYTES: usize>(slot: &mut Secret<BYTES>, mut bytes: [u8; BYTES]) {
    *slot.as_bytes_mut() = bytes;
    wipe(&mut bytes);
}

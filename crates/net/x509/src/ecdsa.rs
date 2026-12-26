// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 Manuel Baesler and contributors

//! The encoder of an ECDSA signature: `ECDSA-Sig-Value` of RFC 5480,
//! appendix A, a `SEQUENCE` of the two `INTEGER`s `r` and `s`. RFC 8446,
//! section 4.2.3 carries it in a `CertificateVerify`, a certificate in its
//! signature field. `algorithm` holds the parser.

use crate::error::X509Error;

/// Bytes of the longest encoding of a P-256 signature: two integers of
/// thirty-two bytes, a sign byte before each, and three headers.
pub const MAX_P256_SIGNATURE: usize = 72;
/// Bytes of the longest encoding of a P-384 signature.
pub const MAX_P384_SIGNATURE: usize = 104;

/// The tag of a `SEQUENCE`.
const SEQUENCE: u8 = 0x30;
/// The tag of an `INTEGER`.
const INTEGER: u8 = 0x02;
/// The first length the short form cannot hold.
const LONG_FORM: usize = 0x80;

/// Writes `r` and `s`, unsigned and big-endian, as a DER `ECDSA-Sig-Value`
/// into `out` and returns the length.
///
/// Each integer is as short as DER demands: no leading zero, except the
/// one that keeps a value with a set high bit positive.
///
/// # Errors
///
/// [`X509Error::BufferTooSmall`] when `out` is shorter than the encoding;
/// [`X509Error::BadSignature`] when the two integers need more than 127
/// bytes, which no curve of this system does.
pub fn encode_signature(r: &[u8], s: &[u8], out: &mut [u8]) -> Result<usize, X509Error> {
    let r = Integer::new(r)?;
    let s = Integer::new(s)?;
    let content = r.encoded_len().wrapping_add(s.encoded_len());
    let header = [SEQUENCE, short_length(content)?];
    let total = content.wrapping_add(header.len());
    let target = out.get_mut(..total).ok_or(X509Error::BufferTooSmall)?;
    let bytes = header.into_iter().chain(r.bytes()).chain(s.bytes());
    for (slot, byte) in target.iter_mut().zip(bytes) {
        *slot = byte;
    }
    Ok(total)
}

/// An unsigned integer on its way into DER.
struct Integer<'a> {
    /// The tag and the length.
    header: [u8; 2],
    /// Whether a zero byte precedes the digits.
    padded: bool,
    /// The value without leading zeros; empty for zero.
    digits: &'a [u8],
}

impl<'a> Integer<'a> {
    /// The integer of the big-endian `value`.
    fn new(value: &'a [u8]) -> Result<Integer<'a>, X509Error> {
        let mut digits = value;
        while let Some((0, rest)) = digits.split_first() {
            digits = rest;
        }
        // Zero is one zero byte, which the padding supplies.
        let padded = digits.first().is_none_or(|first| first & 0x80 != 0);
        let content = digits.len().saturating_add(usize::from(padded));
        Ok(Integer {
            header: [INTEGER, short_length(content)?],
            padded,
            digits,
        })
    }

    /// Bytes of the encoding.
    fn encoded_len(&self) -> usize {
        self.bytes().count()
    }

    /// The encoding.
    fn bytes(&self) -> impl Iterator<Item = u8> {
        let padding = self.padded.then_some(0);
        self.header
            .into_iter()
            .chain(padding)
            .chain(self.digits.iter().copied())
    }
}

/// `length` as the one byte of the short form.
fn short_length(length: usize) -> Result<u8, X509Error> {
    u8::try_from(length)
        .ok()
        .filter(|_| length < LONG_FORM)
        .ok_or(X509Error::BadSignature)
}

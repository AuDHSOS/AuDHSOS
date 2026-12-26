// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 Manuel Baesler and contributors

#![cfg_attr(not(test), no_std)]
#![forbid(unsafe_code)]
#![doc = include_str!("../README.md")]

pub mod algorithm;
pub mod anchors;
#[cfg(any(test, feature = "test-certificates"))]
pub mod builder;
pub mod certificate;
pub mod ecdsa;
pub mod error;
pub mod name;
pub mod oid;
pub mod path;
#[cfg(any(test, feature = "test-certificates"))]
pub mod test_keys;

pub use algorithm::{SignatureAlgorithm, SubjectPublicKey};
pub use anchors::Anchors;
pub use certificate::{BasicConstraints, Certificate, DnsNames, GeneralNames, KeyUsage, Validity};
pub use ecdsa::encode_signature;
pub use error::X509Error;
pub use name::{ServerName, matches};
pub use path::{MAX_CHAIN, TrustAnchor, TrustAnchors, verify_chain};

#[cfg(test)]
mod tests;

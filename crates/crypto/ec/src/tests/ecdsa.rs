// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 Manuel Baesler and contributors

//! The private keys of P-256 and P-384 against RFC 6979, appendices A.2.5
//! and A.2.6, and against the arithmetic of verification: the Jacobian
//! formulas and the operations of `Element`. That reference has its own
//! point formulas and final reductions; it shares with the signer the
//! constants of the curves, the Montgomery product before its last
//! subtraction, `add_limbs`, `subtract`, and the nonce derivation. The
//! vectors of the RFC share nothing.

use crypto_hash::Hash;
use test_support::generators::{bytes, vec};
use test_support::property::{Config, check_with};

use crate::complete;
use crate::ecdsa::{PrivateKey, Signature, Suite};
use crate::error::EcError;
use crate::jacobian::{Curve, Point};
use crate::montgomery::{Element, Params};
use crate::nonce::{Generator, in_range};
use crate::p256::point::P256;
use crate::p384::point::P384;
use crate::secret::SecretElement;
use crate::tests::{hex, unhex, unhex32};

/// The numbers of one suite, in hexadecimal.
struct Numbers {
    /// The secret of the appendix of RFC 6979.
    secret: &'static str,
    /// Its public key, uncompressed.
    public: &'static str,
    /// The group order `n`.
    order: &'static str,
    /// Message, `k`, `r`, `s` of the appendix, with the hash of the suite.
    vectors: [[&'static str; 4]; 2],
}

/// RFC 6979, appendix A.2.5, with SHA-256.
const P256_NUMBERS: Numbers = Numbers {
    secret: "c9afa9d845ba75166b5c215767b1d6934e50c3db36e89b127b8a622b120f6721",
    public: "0460fed4ba255a9d31c961eb74c6356d68c049b8923b61fa6ce669622e60f29fb6\
             7903fe1008b8bc99a41ae9e95628bc64f2f1b20c2d7e9f5177a3c294d4462299",
    order: "ffffffff00000000ffffffffffffffffbce6faada7179e84f3b9cac2fc632551",
    vectors: [
        [
            "sample",
            "a6e3c57dd01abe90086538398355dd4c3b17aa873382b0f24d6129493d8aad60",
            "efd48b2aacb6a8fd1140dd9cd45e81d69d2c877b56aaf991c34d0ea84eaf3716",
            "f7cb1c942d657c41d436c7a1b6e29f65f3e900dbb9aff4064dc4ab2f843acda8",
        ],
        [
            "test",
            "d16b6ae827f17175e040871a1c7ec3500192c4c92677336ec2537acaee0008e0",
            "f1abb023518351cd71d881567b1ea663ed3efcf6c5132b354f28d3b0b7d38367",
            "019f4113742a2b14bd25926b49c649155f267e60d3814b4c0cc84250e46f0083",
        ],
    ],
};

/// RFC 6979, appendix A.2.6, with SHA-384.
const P384_NUMBERS: Numbers = Numbers {
    secret: "6b9d3dad2e1b8c1c05b19875b6659f4de23c3b667bf297ba9aa47740787137d8\
             96d5724e4c70a825f872c9ea60d2edf5",
    public: "04ec3a4e415b4e19a4568618029f427fa5da9a8bc4ae92e02e06aae5286b300c64\
             def8f0ea9055866064a254515480bc13\
             8015d9b72d7d57244ea8ef9ac0c621896708a59367f9dfb9f54ca84b3f1c9db1\
             288b231c3ae0d4fe7344fd2533264720",
    order: "ffffffffffffffffffffffffffffffffffffffffffffffffc7634d81f4372ddf\
            581a0db248b0a77aecec196accc52973",
    vectors: [
        [
            "sample",
            "94ed910d1a099dad3254e9242ae85abde4ba15168eaf0ca87a555fd56d10fbca\
             2907e3e83ba95368623b8c4686915cf9",
            "94edbb92a5ecb8aad4736e56c691916b3f88140666ce9fa73d64c4ea95ad133c\
             81a648152e44acf96e36dd1e80fabe46",
            "99ef4aeb15f178cea1fe40db2603138f130e740a19624526203b6351d0a3a94f\
             a329c145786e679e7b82c71a38628ac8",
        ],
        [
            "test",
            "015ee46a5bf88773ed9123a5ab0807962d193719503c527b031b4c2d225092ad\
             a71f4a459bc0da98adb95837db8312ea",
            "8203b63d3c853e8d77227fb377bcf7b7b772e97892a80f36ab775d509d7a5feb\
             0542a7f0812998da8f1dd3ca3cf023db",
            "ddd0760448d42d8a43af45af836fce4de8be06b485e9b61b827c2f13173923e0\
             6a739f040649a667bf3b828246baa5a5",
        ],
    ],
};

/// The bytes of a hexadecimal string of the width `BYTES`.
fn fixed<const BYTES: usize>(text: &str) -> [u8; BYTES] {
    unhex(text).try_into().expect("the string has the width")
}

/// The least significant byte of a big-endian value.
fn last<const BYTES: usize>(value: &mut [u8; BYTES]) -> &mut u8 {
    value.last_mut().expect("the value has bytes")
}

/// `value`, big-endian.
fn small<const BYTES: usize>(value: u8) -> [u8; BYTES] {
    let mut encoded = [0u8; BYTES];
    *last(&mut encoded) = value;
    encoded
}

/// `value` with its last byte moved by `step`, which carries nowhere for
/// the two orders.
fn nudged<const BYTES: usize>(mut value: [u8; BYTES], step: i8) -> [u8; BYTES] {
    let byte = last(&mut value);
    *byte = byte.checked_add_signed(step).expect("no carry");
    value
}

/// The affine coordinates of a Jacobian point.
fn affine<S: Curve<N>, const N: usize, const BYTES: usize>(
    point: Point<S, N, BYTES>,
) -> Option<([u8; BYTES], [u8; BYTES])> {
    point.to_affine().map(|(x, y)| (x.to_bytes(), y.to_bytes()))
}

/// The signature for a given nonce by the Jacobian multiplication and the
/// field operations of verification.
#[expect(
    clippy::many_single_char_names,
    reason = "the signature components are named as in the standard"
)]
fn reference_signature<S: Suite<N, BYTES>, const N: usize, const BYTES: usize>(
    secret: &[u8; BYTES],
    nonce: &[u8; BYTES],
    digest: &[u8; BYTES],
) -> Signature<BYTES> {
    let scalar = Element::<S::Order, N, BYTES>::from_bytes_reduced;
    let (x, _) = affine(Point::<S, N, BYTES>::generator().mul(nonce)).expect("k is in range");
    let r = scalar(&x);
    let (e, d, k) = (scalar(digest), scalar(secret), scalar(nonce));
    let s = k.invert().mul(e.add(r.mul(d)));
    (r.to_bytes(), s.to_bytes())
}

/// The nonce of the signer.
fn nonce_of<S: Suite<N, BYTES>, const N: usize, const BYTES: usize>(
    secret: &[u8; BYTES],
    digest: &[u8; BYTES],
) -> [u8; BYTES] {
    let reduced = Element::<S::Order, N, BYTES>::from_bytes_reduced(digest).to_bytes();
    *Generator::<S, N, BYTES>::new(secret, &reduced)
        .nonce()
        .as_bytes()
}

/// Signs, compares key and signature with the reference, and verifies.
fn check_signature<S: Suite<N, BYTES>, const N: usize, const BYTES: usize, const PUBLIC: usize>(
    secret: &[u8; BYTES],
    digest: &[u8; BYTES],
) -> Result<(), String> {
    let key = PrivateKey::<S, N, BYTES, PUBLIC>::new(secret).map_err(|error| error.to_string())?;
    let (x, y) = affine(Point::<S, N, BYTES>::generator().mul(secret)).ok_or("identity")?;
    if key.public_key().to_vec() != [&[0x04], x.as_slice(), &y].concat() {
        return Err(format!("public key of {}", hex(secret)));
    }
    let (r, s) = key.sign_digest(digest).map_err(|error| error.to_string())?;
    let nonce = nonce_of::<S, N, BYTES>(secret, digest);
    if (r, s) != reference_signature::<S, N, BYTES>(secret, &nonce, digest) {
        return Err(format!("key {} digest {}", hex(secret), hex(digest)));
    }
    S::parse(key.public_key())
        .and_then(|public| S::verify(public, digest, &r, &s))
        .map_err(|error| error.to_string())
}

/// The vectors of the appendix, through the message.
fn appendix<S: Suite<N, BYTES>, const N: usize, const BYTES: usize, const PUBLIC: usize>(
    numbers: &Numbers,
) {
    let secret = fixed::<BYTES>(numbers.secret);
    let key = PrivateKey::<S, N, BYTES, PUBLIC>::new(&secret).expect("in range");
    assert_eq!(hex(key.public_key()), numbers.public);
    for [message, k, r, s] in numbers.vectors {
        let digest = S::Hash::digest(message.as_bytes());
        assert_eq!(hex(&nonce_of::<S, N, BYTES>(&secret, &digest)), k);
        let signature = key.sign(message.as_bytes()).expect("it verifies");
        assert_eq!(hex(&signature.0), r, "r of {message}");
        assert_eq!(hex(&signature.1), s, "s of {message}");
        assert_eq!(key.sign_digest(&digest), Ok(signature));
    }
}

#[test]
fn the_appendices_give_key_nonce_and_signature() {
    appendix::<P256, 4, 32, 65>(&P256_NUMBERS);
    appendix::<P384, 6, 48, 97>(&P384_NUMBERS);
}

/// The rejection loop of RFC 6979, section 3.2, step h. A search over
/// `2^30.4` digests found this one, whose first candidate starts with
/// `ffffffff` `f4933b6c` and lies above the order of P-256. Nonce and
/// signature were computed outside this repository, with the integers of
/// Python. The rate of `2^-194` puts such a digest for P-384 out of reach.
#[test]
fn a_candidate_above_the_order_is_rejected() {
    let secret = unhex32(P256_NUMBERS.secret);
    let digest = unhex32("0000000000000000000000000000000000000000000000000000000052071dea");
    assert_eq!(
        hex(&nonce_of::<P256, 4, 32>(&secret, &digest)),
        "bd6e58ab8b2977da242546b7d8c76ddd61198674d367abdbba2583e0e9ce8ba4"
    );
    let (r, s) = crate::p256::PrivateKey::new(&secret)
        .and_then(|key| key.sign_digest(&digest))
        .expect("the signature verifies");
    assert_eq!(
        hex(&r),
        "771fb6f3d2526600a7bddee2da9532277407cdc2a83ea5ac5cd0ad93a794346a"
    );
    assert_eq!(
        hex(&s),
        "2f8f8c9accc6eb385e41ab5fe9ade15ed2319a9a55e20d6a7fd1287fd41a437e"
    );
}

/// The edges of the scalar range at the constructor, and the two keys at
/// them: the generator and its negation.
fn range<S: Suite<N, BYTES>, const N: usize, const BYTES: usize, const PUBLIC: usize>(
    numbers: &Numbers,
) {
    let order = fixed::<BYTES>(numbers.order);
    for (name, scalar, accepted) in [
        ("0", [0u8; BYTES], false),
        ("1", small(1), true),
        ("2", small(2), true),
        ("n - 1", nudged(order, -1), true),
        ("n", order, false),
        ("n + 1", nudged(order, 1), false),
        ("all ones", [0xFF; BYTES], false),
    ] {
        assert_eq!(
            in_range::<S::Order, N, BYTES>(&scalar).is_true(),
            accepted,
            "{name}"
        );
        assert_eq!(
            PrivateKey::<S, N, BYTES, PUBLIC>::new(&scalar).err(),
            (!accepted).then_some(EcError::InvalidScalar),
            "{name}"
        );
    }

    let (x, y) = Point::<S, N, BYTES>::generator()
        .to_affine()
        .expect("a point");
    for (scalar, y) in [(small(1), y), (nudged(order, -1), y.neg())] {
        let key = PrivateKey::<S, N, BYTES, PUBLIC>::new(&scalar).expect("in range");
        assert_eq!(
            hex(key.public_key()),
            format!("04{}{}", hex(&x.to_bytes()), hex(&y.to_bytes()))
        );
    }
}

#[test]
fn the_scalar_range_ends_at_the_order() {
    range::<P256, 4, 32, 65>(&P256_NUMBERS);
    range::<P384, 6, 48, 97>(&P384_NUMBERS);
}

/// Edge keys over edge digests. A digest at or above the order signs like
/// its reduction.
fn edges<S: Suite<N, BYTES>, const N: usize, const BYTES: usize, const PUBLIC: usize>(
    numbers: &Numbers,
) {
    let order = fixed::<BYTES>(numbers.order);
    let secret = fixed::<BYTES>(numbers.secret);
    for secret in [small(1), small(2), secret, nudged(order, -1)] {
        for digest in [
            [0u8; BYTES],
            small(1),
            nudged(order, -1),
            order,
            nudged(order, 1),
            [0xFF; BYTES],
        ] {
            assert_eq!(
                check_signature::<S, N, BYTES, PUBLIC>(&secret, &digest),
                Ok(())
            );
        }
    }
    let key = PrivateKey::<S, N, BYTES, PUBLIC>::new(&secret).expect("in range");
    assert_eq!(key.sign_digest(&order), key.sign_digest(&[0u8; BYTES]));
    assert_eq!(
        key.sign_digest(&nudged(order, 1)),
        key.sign_digest(&small(1))
    );
}

#[test]
fn edge_keys_sign_edge_digests() {
    edges::<P256, 4, 32, 65>(&P256_NUMBERS);
    edges::<P384, 6, 48, 97>(&P384_NUMBERS);
}

/// The signer against the verification arithmetic for generated keys and
/// digests. One case is six multiplications without optimization, so the
/// count is below the default.
fn agreement<S: Suite<N, BYTES>, const N: usize, const BYTES: usize, const PUBLIC: usize>(
    name: &str,
) {
    let config = Config {
        cases: 48,
        ..Config::default()
    };
    let result = check_with(&config, name, &vec(bytes(BYTES..=BYTES), 2..=2), |parts| {
        let [secret, digest] = parts.as_slice() else {
            return Err("the generator produced another count".to_owned());
        };
        let secret: [u8; BYTES] = secret.as_slice().try_into().map_err(|_| "width")?;
        let digest: [u8; BYTES] = digest.as_slice().try_into().map_err(|_| "width")?;
        if !in_range::<S::Order, N, BYTES>(&secret).is_true() {
            return Ok(());
        }
        check_signature::<S, N, BYTES, PUBLIC>(&secret, &digest)
    });
    assert!(result.is_ok(), "{}", result.unwrap_err());
}

#[test]
fn property_the_p256_signer_agrees_with_the_verification_arithmetic() {
    agreement::<P256, 4, 32, 65>("p256_signer_reference");
}

#[test]
fn property_the_p384_signer_agrees_with_the_verification_arithmetic() {
    agreement::<P384, 6, 48, 97>("p384_signer_reference");
}

/// The complete formulas against the Jacobian ones, the neutral element,
/// doubling, and scalars with leading zeros included.
fn formulas<S: Suite<N, BYTES>, const N: usize, const BYTES: usize>(numbers: &Numbers) {
    let secret_affine = |point: complete::Point<S, N, BYTES>| {
        let (x, y, identity) = point.to_affine_secret();
        (!identity.is_true()).then(|| (x.to_bytes(), y.to_bytes()))
    };
    let generator = complete::Point::<S, N, BYTES>::generator();
    let identity = complete::Point::<S, N, BYTES>::identity();
    let expected = Point::<S, N, BYTES>::generator();
    assert_eq!(secret_affine(identity), None);
    assert_eq!(secret_affine(identity.double()), None);
    assert_eq!(secret_affine(generator.add(identity)), affine(expected));
    assert_eq!(secret_affine(identity.add(generator)), affine(expected));
    let twice = affine(expected.double());
    assert_eq!(secret_affine(generator.add(generator)), twice);
    assert_eq!(secret_affine(generator.double()), twice);

    let order = fixed::<BYTES>(numbers.order);
    let mut high_bit = [0u8; BYTES];
    high_bit[0] = 0x80;
    for scalar in [
        [0u8; BYTES],
        small(1),
        small(2),
        small(255),
        high_bit,
        nudged(order, -1),
        order,
        nudged(order, 1),
        [0xFF; BYTES],
    ] {
        assert_eq!(
            secret_affine(generator.mul_secret(&scalar)),
            affine(expected.mul(&scalar)),
            "{}",
            hex(&scalar)
        );
    }
}

#[test]
fn the_complete_formulas_agree_with_the_jacobian_ones() {
    formulas::<P256, 4, 32>(&P256_NUMBERS);
    formulas::<P384, 6, 48>(&P384_NUMBERS);
}

/// The operations of `SecretElement` against those of `Element`, over every
/// pair of `encodings` of one modulus.
fn operations<P: Params<N>, const N: usize, const BYTES: usize>(encodings: &[[u8; BYTES]]) {
    let secret = |encoded| SecretElement::<P, N, BYTES>::from_bytes(encoded);
    for left in encodings {
        let a = Element::<P, N, BYTES>::from_bytes_reduced(left);
        let (x, below) = secret(left);
        assert_eq!(x.to_bytes(), a.to_bytes(), "{}", hex(left));
        assert_eq!(SecretElement::from(a).to_bytes(), a.to_bytes());
        assert_eq!(
            below.is_true(),
            Element::<P, N, BYTES>::from_canonical(left).is_some(),
            "{}",
            hex(left)
        );
        assert_eq!(x.invert().to_bytes(), a.invert().to_bytes());
        assert_eq!(x.square().to_bytes(), a.square().to_bytes());
        assert_eq!(x.is_zero().is_true(), a.is_zero());
        for right in encodings {
            let b = Element::<P, N, BYTES>::from_bytes_reduced(right);
            let (y, _) = secret(right);
            assert_eq!(x.add(y).to_bytes(), a.add(b).to_bytes());
            assert_eq!(x.sub(y).to_bytes(), a.sub(b).to_bytes());
            assert_eq!(x.mul(y).to_bytes(), a.mul(b).to_bytes());
        }
    }
}

/// The encodings around both moduli of a suite.
fn both_moduli<S: Suite<N, BYTES>, const N: usize, const BYTES: usize>(numbers: &Numbers) {
    let order = fixed::<BYTES>(numbers.order);
    let mut prime = [0u8; BYTES];
    let limbs = <S::Field as Params<N>>::MODULUS;
    for (chunk, limb) in prime.rchunks_mut(8).zip(limbs) {
        chunk.copy_from_slice(&limb.to_be_bytes());
    }
    let encodings = [
        [0u8; BYTES],
        small(1),
        small(7),
        fixed(numbers.secret),
        nudged(order, -1),
        order,
        nudged(order, 1),
        nudged(prime, -1),
        prime,
        [0xFF; BYTES],
    ];
    operations::<S::Field, N, BYTES>(&encodings);
    operations::<S::Order, N, BYTES>(&encodings);
}

#[test]
fn the_secret_field_operations_agree_with_the_public_ones() {
    both_moduli::<P256, 4, 32>(&P256_NUMBERS);
    both_moduli::<P384, 6, 48>(&P384_NUMBERS);
}

#[test]
fn clearing_leaves_zeros() {
    let mut element = SecretElement::<crate::p256::field::Order, 4, 32>::one();
    assert_eq!(format!("{element:?}"), "SecretElement");
    element.clear();
    assert_eq!(element.to_bytes(), [0u8; 32]);
    let mut point = complete::Point::<P384, 6, 48>::generator();
    point.clear();
    let (x, y, identity) = point.to_affine_secret();
    assert_eq!((x.to_bytes(), y.to_bytes()), ([0u8; 48], [0u8; 48]));
    assert!(identity.is_true());
}

/// What a fault would produce is refused and wiped.
fn refusals<S: Suite<N, BYTES>, const N: usize, const BYTES: usize, const PUBLIC: usize>(
    numbers: &Numbers,
) {
    let key = PrivateKey::<S, N, BYTES, PUBLIC>::new(&fixed(numbers.secret)).expect("in range");
    let digest = S::Hash::digest(b"sample");
    let (r, s) = key.sign(b"sample").expect("the signature verifies");
    let mut wrong_r = r;
    *last(&mut wrong_r) ^= 1;
    let mut wrong_s = s;
    wrong_s[0] ^= 0x80;
    let other = S::Hash::digest(b"test");
    let zero = [0u8; BYTES];
    for (name, digest, r, s, accepted) in [
        ("no fault", digest, r, s, true),
        ("a fault in r", digest, wrong_r, s, false),
        ("a fault in s", digest, r, wrong_s, false),
        ("r = 0", digest, zero, s, false),
        ("s = 0", digest, r, zero, false),
        ("a fault in the digest", other, r, s, false),
    ] {
        let (mut left_r, mut left_s) = (r, s);
        let result = key.release(&digest, &mut left_r, &mut left_s);
        let expected = if accepted {
            (Ok(()), r, s)
        } else {
            (Err(EcError::BadSignature), zero, zero)
        };
        assert_eq!((result, left_r, left_s), expected, "{name}");
    }
}

#[test]
fn a_signature_that_does_not_verify_is_not_released() {
    refusals::<P256, 4, 32, 65>(&P256_NUMBERS);
    refusals::<P384, 6, 48, 97>(&P384_NUMBERS);
}

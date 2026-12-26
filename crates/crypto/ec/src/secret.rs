// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 Manuel Baesler and contributors

//! A secret element of one of the four moduli (D-200).
//!
//! The values are those of [`mod@crate::montgomery`], the operations have no
//! branch and no index on an operand. The type is separate, so the
//! variable-time operations of `Element` are out of reach: a secret leaves
//! only through [`SecretElement::to_bytes`], by name.

use core::marker::PhantomData;

use crypto_bignum::{add_limbs, montgomery_secret, subtract};
use crypto_ct::{Choice, ct_select_u64, wipe_u64};

use crate::montgomery::{Element, Params, bit_of, inversion_exponent, limbs_of};

/// A secret element of the field `P`, in Montgomery form.
///
/// The type has no `PartialEq`, and `Debug` prints its name. It is `Copy`
/// and carries no `Drop`, so the holder calls [`SecretElement::clear`].
///
/// ```compile_fail,E0369
/// use crypto_ec::{p256::field::Order, secret::SecretElement};
/// fn equal(a: SecretElement<Order, 4, 32>, b: SecretElement<Order, 4, 32>) -> bool {
///     a == b
/// }
/// ```
///
/// ```compile_fail,E0308
/// use crypto_ec::{p256::field::{Element, Order}, secret::SecretElement};
/// fn mixed(public: Element<Order>, secret: SecretElement<Order, 4, 32>) -> Element<Order> {
///     public.mul(secret)
/// }
/// ```
pub struct SecretElement<P: Params<N>, const N: usize, const BYTES: usize> {
    /// The value times `2^(64*N)`, modulo the parameter.
    limbs: [u64; N],
    /// Which modulus this element belongs to.
    marker: PhantomData<P>,
}

/// Written out for the reason given at [`Element`].
impl<P: Params<N>, const N: usize, const BYTES: usize> Copy for SecretElement<P, N, BYTES> {}

#[expect(
    clippy::expl_impl_clone_on_copy,
    reason = "a derive would add a bound on the parameter that the type does not need"
)]
impl<P: Params<N>, const N: usize, const BYTES: usize> Clone for SecretElement<P, N, BYTES> {
    fn clone(&self) -> SecretElement<P, N, BYTES> {
        *self
    }
}

impl<P: Params<N>, const N: usize, const BYTES: usize> core::fmt::Debug
    for SecretElement<P, N, BYTES>
{
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.write_str("SecretElement")
    }
}

/// A public value enters secret arithmetic freely.
impl<P: Params<N>, const N: usize, const BYTES: usize> From<Element<P, N, BYTES>>
    for SecretElement<P, N, BYTES>
{
    fn from(value: Element<P, N, BYTES>) -> SecretElement<P, N, BYTES> {
        SecretElement::from_montgomery(value.limbs())
    }
}

impl<P: Params<N>, const N: usize, const BYTES: usize> SecretElement<P, N, BYTES> {
    /// The encoding is exactly as wide as the limbs, as for [`Element`].
    const WIDTH_MATCHES_LIMBS: () = assert!(BYTES == N.wrapping_mul(8));

    /// Zero.
    #[must_use]
    pub const fn zero() -> SecretElement<P, N, BYTES> {
        SecretElement::from_montgomery([0; N])
    }

    /// One.
    #[must_use]
    pub const fn one() -> SecretElement<P, N, BYTES> {
        SecretElement::from_montgomery(P::ONE)
    }

    /// An element from limbs that are already in Montgomery form.
    #[must_use]
    pub const fn from_montgomery(limbs: [u64; N]) -> SecretElement<P, N, BYTES> {
        SecretElement {
            limbs,
            marker: PhantomData,
        }
    }

    /// The element the big-endian bytes encode, reduced, and whether the
    /// encoded value was below the modulus.
    #[must_use]
    pub fn from_bytes(bytes: &[u8; BYTES]) -> (SecretElement<P, N, BYTES>, Choice) {
        let () = Self::WIDTH_MATCHES_LIMBS;
        let mut value: [u64; N] = limbs_of(bytes);
        let mut difference = value;
        let borrow = subtract(&mut difference, &P::MODULUS);
        let below = !Choice::is_zero_u64(borrow);
        for (slot, reduced) in value.iter_mut().zip(difference) {
            *slot = ct_select_u64(below, *slot, reduced);
        }
        let mut limbs = [0u64; N];
        montgomery_secret(&value, &P::R2, &P::MODULUS, P::N0INV, &mut limbs);
        wipe_u64(&mut value);
        wipe_u64(&mut difference);
        (SecretElement::from_montgomery(limbs), below)
    }

    /// The canonical big-endian encoding.
    #[must_use]
    pub fn to_bytes(self) -> [u8; BYTES] {
        let () = Self::WIDTH_MATCHES_LIMBS;
        let one: [u64; N] = core::array::from_fn(|index| u64::from(index == 0));
        let mut value = [0u64; N];
        montgomery_secret(&self.limbs, &one, &P::MODULUS, P::N0INV, &mut value);
        let mut bytes = [0u8; BYTES];
        let (chunks, _) = bytes.as_chunks_mut::<8>();
        for (chunk, limb) in chunks.iter_mut().rev().zip(value) {
            *chunk = limb.to_be_bytes();
        }
        bytes
    }

    /// The sum.
    #[must_use]
    #[expect(
        clippy::should_implement_trait,
        reason = "field operations are named after what they are, as in `Element`"
    )]
    pub fn add(self, other: SecretElement<P, N, BYTES>) -> SecretElement<P, N, BYTES> {
        let mut sum = self.limbs;
        let carry = add_limbs(&mut sum, &other.limbs);
        let mut difference = sum;
        let borrow = subtract(&mut difference, &P::MODULUS);
        // Reduce when the sum spilled past the top limb or is not below the modulus.
        let reduce = !Choice::is_zero_u64(carry) | Choice::is_zero_u64(borrow);
        SecretElement::select(
            reduce,
            SecretElement::from_montgomery(difference),
            SecretElement::from_montgomery(sum),
        )
    }

    /// The difference.
    #[must_use]
    #[expect(
        clippy::should_implement_trait,
        reason = "field operations are named after what they are, as in `Element`"
    )]
    pub fn sub(self, other: SecretElement<P, N, BYTES>) -> SecretElement<P, N, BYTES> {
        let mut limbs = self.limbs;
        let borrow = subtract(&mut limbs, &other.limbs);
        let mask = (!Choice::is_zero_u64(borrow)).mask_u64();
        let mut modulus = P::MODULUS;
        for limb in &mut modulus {
            *limb &= mask;
        }
        let _ = add_limbs(&mut limbs, &modulus);
        SecretElement::from_montgomery(limbs)
    }

    /// The product.
    #[must_use]
    #[expect(
        clippy::should_implement_trait,
        reason = "field operations are named after what they are, as in `Element`"
    )]
    pub fn mul(self, other: SecretElement<P, N, BYTES>) -> SecretElement<P, N, BYTES> {
        let mut limbs = [0u64; N];
        montgomery_secret(&self.limbs, &other.limbs, &P::MODULUS, P::N0INV, &mut limbs);
        SecretElement::from_montgomery(limbs)
    }

    /// The square.
    #[must_use]
    pub fn square(self) -> SecretElement<P, N, BYTES> {
        self.mul(self)
    }

    /// The inverse, as the power `modulus - 2`. The exponent is public, so
    /// the loop branches on its bits and on nothing else. The inverse of
    /// zero is zero.
    #[must_use]
    pub fn invert(self) -> SecretElement<P, N, BYTES> {
        let exponent = inversion_exponent::<P, N>();
        let bits = u32::try_from(N).unwrap_or(0).wrapping_mul(64);
        let mut result = SecretElement::one();
        for position in (0..bits).rev() {
            result = result.square();
            if bit_of(exponent, position) == 1 {
                result = result.mul(self);
            }
        }
        result
    }

    /// Whether the element is zero.
    #[must_use]
    pub fn is_zero(self) -> Choice {
        let combined = self
            .limbs
            .iter()
            .fold(0u64, |accumulator, limb| accumulator | limb);
        Choice::is_zero_u64(combined)
    }

    /// `a` when `choice` is true, `b` otherwise, without a branch.
    #[must_use]
    pub fn select(
        choice: Choice,
        a: SecretElement<P, N, BYTES>,
        b: SecretElement<P, N, BYTES>,
    ) -> SecretElement<P, N, BYTES> {
        let mut limbs = b.limbs;
        for (slot, left) in limbs.iter_mut().zip(a.limbs) {
            *slot = ct_select_u64(choice, left, *slot);
        }
        SecretElement::from_montgomery(limbs)
    }

    /// Overwrites the limbs.
    pub fn clear(&mut self) {
        wipe_u64(&mut self.limbs);
    }
}

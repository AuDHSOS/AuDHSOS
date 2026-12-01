// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 Manuel Baesler and contributors

//! The group of a short Weierstrass curve whose `a` is minus three, in
//! homogeneous projective coordinates, for a secret scalar (D-199).
//!
//! A point is `(X : Y : Z)` with `x = X / Z` and `y = Y / Z`; `(0 : 1 : 0)`
//! is the neutral element. The addition and the doubling are Algorithms 4
//! and 6 of Renes, Costello and Batina, section 3.2
//! (`docs/iacr/2015-1060.pdf`). Both are complete: one sequence of field
//! operations serves every pair of points, the neutral element and `P + P`
//! included, so no branch depends on a point.
//!
//! Every field operation here is a `_secret` one of
//! [`mod@crate::montgomery`], and the multiplication adds at every bit and
//! keeps the sum behind a mask, as `ed25519::Point::mul_secret` does (D-135).
//! [`mod@crate::jacobian`] stays the arithmetic of verification.

use crypto_ct::Choice;

use crate::jacobian::Curve;
use crate::montgomery::Element;

/// An element of the field of `C`.
type Fp<C, const N: usize, const BYTES: usize> = Element<<C as Curve<N>>::Field, N, BYTES>;

/// A point of the curve `C` in homogeneous projective coordinates.
#[derive(Clone, Copy, Debug)]
pub struct Point<C: Curve<N>, const N: usize, const BYTES: usize> {
    /// `x * Z`.
    x: Fp<C, N, BYTES>,
    /// `y * Z`.
    y: Fp<C, N, BYTES>,
    /// The denominator; zero for the neutral element.
    z: Fp<C, N, BYTES>,
}

impl<C: Curve<N>, const N: usize, const BYTES: usize> Point<C, N, BYTES> {
    /// The neutral element.
    #[must_use]
    pub const fn identity() -> Point<C, N, BYTES> {
        Point {
            x: Fp::<C, N, BYTES>::zero(),
            y: Fp::<C, N, BYTES>::one(),
            z: Fp::<C, N, BYTES>::zero(),
        }
    }

    /// The base point.
    #[must_use]
    pub const fn generator() -> Point<C, N, BYTES> {
        Point {
            x: Fp::<C, N, BYTES>::from_montgomery(C::GENERATOR_X),
            y: Fp::<C, N, BYTES>::from_montgomery(C::GENERATOR_Y),
            z: Fp::<C, N, BYTES>::one(),
        }
    }

    /// The point with affine coordinates `(x, y)`. The caller has checked
    /// the curve equation; [`crate::jacobian::Point::from_affine`] does.
    #[must_use]
    pub const fn from_checked_affine(x: Fp<C, N, BYTES>, y: Fp<C, N, BYTES>) -> Point<C, N, BYTES> {
        Point {
            x,
            y,
            z: Fp::<C, N, BYTES>::one(),
        }
    }

    /// The sum: Algorithm 4, `12M + 2m_b + 29a`.
    #[must_use]
    #[expect(
        clippy::should_implement_trait,
        reason = "the operator traits would invite `+` at every call site, where the workspace denies \
                  unchecked arithmetic; group operations are named after what they are"
    )]
    pub fn add(self, other: Point<C, N, BYTES>) -> Point<C, N, BYTES> {
        let b = Fp::<C, N, BYTES>::from_montgomery(C::B);
        let (x1, y1, z1) = (self.x, self.y, self.z);
        let (x2, y2, z2) = (other.x, other.y, other.z);

        let mut t0 = x1.mul_secret(x2);
        let mut t1 = y1.mul_secret(y2);
        let mut t2 = z1.mul_secret(z2);
        let mut t3 = x1.add_secret(y1);
        let mut t4 = x2.add_secret(y2);
        t3 = t3.mul_secret(t4);
        t4 = t0.add_secret(t1);
        t3 = t3.sub_secret(t4);
        t4 = y1.add_secret(z1);
        let mut x3 = y2.add_secret(z2);
        t4 = t4.mul_secret(x3);
        x3 = t1.add_secret(t2);
        t4 = t4.sub_secret(x3);
        x3 = x1.add_secret(z1);
        let mut y3 = x2.add_secret(z2);
        x3 = x3.mul_secret(y3);
        y3 = t0.add_secret(t2);
        y3 = x3.sub_secret(y3);
        let mut z3 = b.mul_secret(t2);
        x3 = y3.sub_secret(z3);
        z3 = x3.add_secret(x3);
        x3 = x3.add_secret(z3);
        z3 = t1.sub_secret(x3);
        x3 = t1.add_secret(x3);
        y3 = b.mul_secret(y3);
        t1 = t2.add_secret(t2);
        t2 = t1.add_secret(t2);
        y3 = y3.sub_secret(t2);
        y3 = y3.sub_secret(t0);
        t1 = y3.add_secret(y3);
        y3 = t1.add_secret(y3);
        t1 = t0.add_secret(t0);
        t0 = t1.add_secret(t0);
        t0 = t0.sub_secret(t2);
        t1 = t4.mul_secret(y3);
        t2 = t0.mul_secret(y3);
        y3 = x3.mul_secret(z3);
        y3 = y3.add_secret(t2);
        x3 = t3.mul_secret(x3);
        x3 = x3.sub_secret(t1);
        z3 = t4.mul_secret(z3);
        t1 = t3.mul_secret(t0);
        z3 = z3.add_secret(t1);

        Point {
            x: x3,
            y: y3,
            z: z3,
        }
    }

    /// Twice the point: Algorithm 6, `8M + 3S + 2m_b + 21a`.
    #[must_use]
    pub fn double(self) -> Point<C, N, BYTES> {
        let b = Fp::<C, N, BYTES>::from_montgomery(C::B);
        let (x, y, z) = (self.x, self.y, self.z);

        let mut t0 = x.square_secret();
        let t1 = y.square_secret();
        let mut t2 = z.square_secret();
        let mut t3 = x.mul_secret(y);
        t3 = t3.add_secret(t3);
        let mut z3 = x.mul_secret(z);
        z3 = z3.add_secret(z3);
        let mut y3 = b.mul_secret(t2);
        y3 = y3.sub_secret(z3);
        let mut x3 = y3.add_secret(y3);
        y3 = x3.add_secret(y3);
        x3 = t1.sub_secret(y3);
        y3 = t1.add_secret(y3);
        y3 = x3.mul_secret(y3);
        x3 = x3.mul_secret(t3);
        t3 = t2.add_secret(t2);
        t2 = t2.add_secret(t3);
        z3 = b.mul_secret(z3);
        z3 = z3.sub_secret(t2);
        z3 = z3.sub_secret(t0);
        t3 = z3.add_secret(z3);
        z3 = z3.add_secret(t3);
        t3 = t0.add_secret(t0);
        t0 = t3.add_secret(t0);
        t0 = t0.sub_secret(t2);
        t0 = t0.mul_secret(z3);
        y3 = y3.add_secret(t0);
        t0 = y.mul_secret(z);
        t0 = t0.add_secret(t0);
        z3 = t0.mul_secret(z3);
        x3 = x3.sub_secret(z3);
        z3 = t0.mul_secret(t1);
        z3 = z3.add_secret(z3);
        z3 = z3.add_secret(z3);

        Point {
            x: x3,
            y: y3,
            z: z3,
        }
    }

    /// The multiple `scalar * self`, `scalar` big-endian. Doubles and adds
    /// at all `8 * BYTES` positions and keeps the sum behind a mask, so the
    /// sequence of operations is the same for every scalar.
    #[must_use]
    pub fn mul_secret(self, scalar: &[u8; BYTES]) -> Point<C, N, BYTES> {
        let mut result = Point::identity();
        for byte in scalar {
            for shift in (0..8u32).rev() {
                result = result.double();
                let sum = result.add(self);
                let bit = Choice::from_lsb(byte.wrapping_shr(shift));
                result = Point::select(bit, sum, result);
            }
        }
        result
    }

    /// `a` when `choice` is true, `b` otherwise, without a branch.
    fn select(choice: Choice, a: Point<C, N, BYTES>, b: Point<C, N, BYTES>) -> Point<C, N, BYTES> {
        Point {
            x: Fp::<C, N, BYTES>::select(choice, a.x, b.x),
            y: Fp::<C, N, BYTES>::select(choice, a.y, b.y),
            z: Fp::<C, N, BYTES>::select(choice, a.z, b.z),
        }
    }

    /// The affine coordinates and whether the point is the neutral element,
    /// whose coordinates are then zero.
    #[must_use]
    pub fn to_affine_secret(self) -> (Fp<C, N, BYTES>, Fp<C, N, BYTES>, Choice) {
        let inverse = self.z.invert_secret();
        (
            self.x.mul_secret(inverse),
            self.y.mul_secret(inverse),
            self.z.is_zero_secret(),
        )
    }
}

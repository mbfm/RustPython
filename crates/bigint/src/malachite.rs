use malachite_base::num::conversion::traits::RoundingInto;
use malachite_base::rounding_modes::RoundingMode;
use malachite_q::Rational;
use num_traits::{One, Zero};

pub use malachite_bigint::{BigInt, BigUint, Sign, ToBigInt, ToBigUint};

/// Round the exact quotient of two integers to a Python float.
///
/// The denominator must be nonzero.
#[must_use]
pub fn true_div(numerator: &BigInt, denominator: &BigInt) -> f64 {
    // Rational has no signed zero. Preserve the division sign before
    // converting a zero numerator, as CPython's long_true_divide does.
    if numerator.is_zero() && denominator.sign() == Sign::Minus {
        return -0.0;
    }
    let rational = Rational::from_integers_ref(numerator.into(), denominator.into());
    // Nearest rounding can return the largest finite value for a quotient
    // slightly beyond it; overflow starts at the halfway rounding boundary.
    let (rounded, _) = rational.rounding_into(RoundingMode::Nearest);
    rounded
}

#[must_use]
pub fn float_to_ratio(value: f64) -> Option<(BigInt, BigInt)> {
    let sign = match core::cmp::PartialOrd::partial_cmp(&value, &0.0)? {
        core::cmp::Ordering::Less => Sign::Minus,
        core::cmp::Ordering::Equal => return Some((BigInt::zero(), BigInt::one())),
        core::cmp::Ordering::Greater => Sign::Plus,
    };
    Rational::try_from(value).ok().map(|x| {
        let (numer, denom) = x.into_numerator_and_denominator();
        (
            BigInt::from_biguint(sign, numer.into()),
            BigUint::from(denom).into(),
        )
    })
}

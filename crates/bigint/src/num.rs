use num_rational::BigRational;
use num_traits::{ToPrimitive, Zero};

pub use num_bigint::{BigInt, BigUint, Sign, ToBigInt, ToBigUint};

#[must_use]
pub fn true_div(numerator: &BigInt, denominator: &BigInt) -> f64 {
    if numerator.is_zero() && denominator.sign() == Sign::Minus {
        return -0.0;
    }
    BigRational::new(numerator.clone(), denominator.clone())
        .to_f64()
        .expect("Failed to convert rational to f64")
}

#[must_use]
pub fn float_to_ratio(value: f64) -> Option<(BigInt, BigInt)> {
    BigRational::from_float(value).map(BigRational::into_raw)
}

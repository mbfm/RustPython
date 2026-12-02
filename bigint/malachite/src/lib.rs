use num_rational::BigRational;
use num_traits::ToPrimitive;

pub use num_bigint::{BigInt, BigUint, Sign, ToBigInt, ToBigUint};

pub fn true_div(numerator: &BigInt, denominator: &BigInt) -> f64 {
    BigRational::new(numerator.clone(), denominator.clone())
        .to_f64()
        .expect("Failed to convert rational to f64")
}

pub fn float_to_ratio(value: f64) -> Option<(BigInt, BigInt)> {
    BigRational::from_float(value).map(BigRational::into_raw)
}

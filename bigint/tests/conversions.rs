use rustpython_bigint::{float_to_ratio, true_div, BigInt};

#[test]
fn true_div_handles_fractions_and_signs() {
    for (numerator, denominator, expected) in [
        (7, 2, 3.5),
        (-7, 2, -3.5),
        (7, -2, -3.5),
        (-7, -2, 3.5),
        (1, 3, 1.0 / 3.0),
        (2, 3, 2.0 / 3.0),
        (6, 2, 3.0),
        (5, 1, 5.0),
        (0, 5, 0.0),
        (0, -5, 0.0),
    ] {
        assert_eq!(
            true_div(&BigInt::from(numerator), &BigInt::from(denominator)),
            expected,
            "{numerator} / {denominator}"
        );
    }
}

#[test]
fn true_div_handles_operands_larger_than_f64() {
    let scale = BigInt::from(1) << 2048usize;
    assert_eq!(true_div(&(&scale * 3), &(&scale * 2)), 1.5);
}

#[test]
fn true_div_rounds_ties_to_even() {
    let denominator = BigInt::from(1) << 53usize;
    assert_eq!(true_div(&(&denominator + 1), &denominator), 1.0);
    assert_eq!(
        true_div(&(&denominator + 3), &denominator),
        f64::from_bits(1.0f64.to_bits() + 2)
    );
}

#[test]
fn true_div_handles_subnormals_and_underflow() {
    let denominator = BigInt::from(1) << 1074usize;
    assert_eq!(true_div(&BigInt::from(1), &denominator), f64::from_bits(1));
    let denominator = denominator << 1usize;
    assert_eq!(true_div(&BigInt::from(1), &denominator).to_bits(), 0);
    assert_eq!(
        true_div(&BigInt::from(-1), &denominator).to_bits(),
        (-0.0f64).to_bits()
    );
}

#[test]
fn true_div_overflows_to_infinity() {
    let numerator = BigInt::from(1) << 1024usize;
    assert_eq!(true_div(&numerator, &BigInt::from(1)), f64::INFINITY);
    assert_eq!(true_div(&-numerator, &BigInt::from(1)), f64::NEG_INFINITY);
}

#[test]
#[should_panic]
fn true_div_rejects_zero_denominator() {
    true_div(&BigInt::from(1), &BigInt::from(0));
}

#[test]
fn float_to_ratio_returns_exact_reduced_fractions() {
    for (value, numerator, denominator) in [
        (0.0, 0, 1),
        (-0.0, 0, 1),
        (42.0, 42, 1),
        (1.5, 3, 2),
        (-1.5, -3, 2),
        (0.125, 1, 8),
        (0.1, 3_602_879_701_896_397i64, 36_028_797_018_963_968i64),
    ] {
        assert_eq!(
            float_to_ratio(value),
            Some((BigInt::from(numerator), BigInt::from(denominator))),
            "{value}"
        );
    }
}

#[test]
fn float_to_ratio_handles_smallest_subnormal() {
    assert_eq!(
        float_to_ratio(f64::from_bits(1)),
        Some((BigInt::from(1), BigInt::from(1) << 1074usize))
    );
}

#[test]
fn float_to_ratio_handles_largest_finite_value() {
    let numerator = ((BigInt::from(1) << 53usize) - 1) << 971usize;
    assert_eq!(float_to_ratio(f64::MAX), Some((numerator, BigInt::from(1))));
}

#[test]
fn float_to_ratio_rejects_non_finite_values() {
    for value in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        assert_eq!(float_to_ratio(value), None);
    }
}

#[test]
fn finite_nonzero_floats_round_trip_exactly() {
    for value in [
        f64::from_bits(1),
        f64::MIN_POSITIVE,
        0.1,
        -1.5,
        f64::MAX,
        f64::MIN,
    ] {
        let (numerator, denominator) = float_to_ratio(value).unwrap();
        assert_eq!(
            true_div(&numerator, &denominator).to_bits(),
            value.to_bits()
        );
    }
}

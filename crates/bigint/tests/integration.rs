use rustpython_bigint::{float_to_ratio, true_div, BigInt};

#[test]
fn test_if_true_div_returns_fraction() {
    assert_eq!(true_div(&BigInt::from(4), &BigInt::from(2)), 2.0);
    assert_eq!(true_div(&BigInt::from(3), &BigInt::from(2)), 1.5);
}

#[test]
#[should_panic]
fn test_if_true_div_panics_when_dividing_by_zero() {
    let _ = true_div(&BigInt::from(4), &BigInt::from(0));
}

#[test]
fn test_if_true_div_preserves_negative_zero() {
    let result = true_div(&BigInt::from(0), &BigInt::from(-2));

    assert_eq!(result, 0.0);
    assert!(result.is_sign_negative());
}

#[test]
fn test_if_float_to_ratio_handles_special_values() {
    let cases = [
        (0.0, Some((BigInt::from(0), BigInt::from(1)))),
        (-0.0, Some((BigInt::from(0), BigInt::from(1)))),
        (-1.5, Some((BigInt::from(-3), BigInt::from(2)))),
        (f64::NAN, None),
        (f64::INFINITY, None),
        (f64::NEG_INFINITY, None),
    ];

    for (input, expected) in cases {
        assert_eq!(float_to_ratio(input), expected);
    }
}

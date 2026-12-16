//! Derivations of either functions with variables, or those without.

/// `f64::EPSILON` is too small.
fn approach_0() -> f64 {
    f64::EPSILON.cbrt()
}

/// Prefer to use `maeth::central_diff()`
/// # Usage
/// f can either be a function (without brackets), or a closure:
/// ```rust
/// use maeth::derivation;
///
/// fn f(x: f64) -> f64 {
///   f64::exp(x)
/// }
/// let x = 1.0;
/// derivation::forward_diff(&f, x); // works
/// derivation::forward_diff(&|x| x * x, x); // works
/// ```
pub fn forward_diff<F>(f: &F, x: f64) -> f64
where
    F: Fn(f64) -> f64,
{
    let h = approach_0();
    (f(x + h) - f(x)) / h
}
/// # Usage
/// f can either be a function (without brackets), or a closure:
/// ```rust
/// use maeth::derivation;
///
/// fn f(x: f64) -> f64 {
///   f64::exp(x)
/// }
/// let x = 1.0;
/// derivation::central_diff(&f, x); // works
/// derivation::central_diff(&|x| x * x, x); // works
/// ```
pub fn central_diff<F>(f: &F, x: f64) -> f64
where
    F: Fn(f64) -> f64,
{
    let h = approach_0();
    (f(x + h) - f(x - h)) / (2.0 * h)
}

/// Will return the derivative as a closure.
pub fn derivative<F>(f: F) -> impl Fn(f64) -> f64
where
    F: Fn(f64) -> f64,
{
    move |x| central_diff(&f, x)
}

#[cfg(test)]
mod tests {
    use super::*;

    use crate::rounding::RoundDigits;

    /// Number of _decimals_ rounded to.
    const DECIMALS: i32 = 6;

    #[test]
    #[allow(clippy::cast_possible_truncation)]
    fn forward_diff_test() {
        let f_x = forward_diff(&|x| x.powf(3.0), 3.0);
        assert_eq!(f_x as i32, 3 * 3i32.pow(2));
    }

    #[test]
    #[allow(clippy::cast_possible_truncation)]
    fn central_diff_test() {
        let f_x = central_diff(&|x| x.powf(2.0), 3.0);
        assert_eq!(f_x as i32, 2 * 3);
    }

    #[test]
    #[allow(clippy::float_cmp)]
    /// Compare manual derivative-calculation with using the function.
    fn log_diff_test() {
        let f = |x: f64| x.powf(x);
        let x = 4.0f64;

        // How to get derivative manually (kinda)

        let y = |x| f(x);
        // ln(a^b) = b*ln(a) <=> ln(y) = ln(x^x) = x * ln(x)
        let y_ln = |x| y(x).ln();
        assert_eq!(y_ln(x), x * x.ln());
        // chain rule: (ln(y))d/dx = (1/y)dy/dx = y'/y
        let ln_lhs = central_diff(&|x| f(x).ln(), x);
        assert_eq!(
            ln_lhs.round_digits(DECIMALS),
            (central_diff(&y, x) / y(x)).round_digits(DECIMALS),
        );
        // product rule: (u*v)d/dx = u'*v+u*v' <=> (x*ln(x))d/dx = 1*ln(x) + x*1/x = ln(x) + 1
        let ln_rhs = central_diff(&|x| x * x.ln(), x);
        assert_eq!(
            ln_rhs.round_digits(DECIMALS),
            (x.ln() + 1.0).round_digits(DECIMALS)
        );
        // y'/y = ln(x)+1
        let y_prime_lhs = y(x) * ln_lhs;
        let y_prime_rhs = y(x) * ln_rhs;
        assert_eq!(y_prime_lhs, y_prime_rhs);

        // Get derivative by just using function

        let diff = central_diff(&f, x);
        assert_eq!(
            diff.round_digits(DECIMALS),
            y_prime_lhs.round_digits(DECIMALS)
        );
    }

    #[test]
    #[allow(clippy::float_cmp)]
    fn derivative_test() {
        let f = |x: f64| x.powf(4.0);
        let f_prime = derivative(f);
        let x = 5.0;
        assert_eq!(
            f_prime(x).round_digits(DECIMALS),
            4.0 * 5.0f64.powf(3.0).round_digits(DECIMALS)
        );
    }
}

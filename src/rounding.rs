//! Simple macro impl rounding to a set number of digits for floats.

/// You wanna round _f32_|_f64_ to `n` digits? Here you go.
pub trait RoundDigits {
    #[must_use]
    fn round_digits(self, digits: i32) -> Self;
}

/// Macro that impl the trait `RoundDigits` for a type.
macro_rules! impl_round_digits {
    // "$t:ty"    == $t is rust-type
    // "$(...),+" == capture one or more params, ',' delimited
    // "$(,)?"    == allow trailing comma
    ($($t:ty),+ $(,)?) => {
        $(impl RoundDigits for $t {
                fn round_digits(self, digits: i32) -> Self {
                    let factor = (10.0 as Self).powi(digits);
                    (self * factor).round() / factor
                }
            })+
    };
}
impl_round_digits!(f32, f64);

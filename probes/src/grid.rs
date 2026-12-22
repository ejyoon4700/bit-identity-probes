//! The grid of arguments the probes share.

/// The leading digits of the grid's arguments.
const MANTISSAS: [f64; 5] = [1.0, 1.1, 1.3, 1.7, 1.9];
/// How often a mantissa is halved to give its least magnitude.
const HALVINGS: u32 = 30;
/// The magnitudes of one mantissa, each eight times the one before.
const STEPS: u32 = 21;

/// The grid's positive arguments: each mantissa from two to the power of minus thirty up to two
/// to the power of thirty, made by exact halving and multiplying.
pub(crate) fn magnitudes() -> Vec<f64> {
    let mut all = Vec::new();
    for mantissa in MANTISSAS {
        let mut value = mantissa;
        for _ in 0..HALVINGS {
            value /= 2.0;
        }
        for _ in 0..STEPS {
            all.push(value);
            value *= 8.0;
        }
    }
    all
}

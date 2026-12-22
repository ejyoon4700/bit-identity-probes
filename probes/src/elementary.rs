//! The elementary functions of the mathematical library over a grid of arguments.

/// The leading digits of the grid's arguments.
const MANTISSAS: [f64; 5] = [1.0, 1.1, 1.3, 1.7, 1.9];
/// How often a mantissa is halved to give its least magnitude.
const HALVINGS: u32 = 30;
/// The magnitudes of one mantissa, each eight times the one before.
const STEPS: u32 = 21;
/// The exponents a base is raised to.
const EXPONENTS: [f64; 3] = [-2.5, 0.5, 3.7];

/// A function of the library that takes one argument.
type OfOneArgument = fn(f64) -> f64;

/// The grid's positive arguments: each mantissa from two to the power of minus thirty up to two
/// to the power of thirty, made by exact halving and multiplying.
fn magnitudes() -> Vec<f64> {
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

/// Every finite result of the functions over the grid, a line a result: the function's name, its
/// arguments and its value, parted by tabs, each number in seventeen significant digits.
#[must_use]
pub fn table() -> String {
    let positive = magnitudes();
    let signed: Vec<f64> = positive.iter().flat_map(|&x| [x, -x]).collect();
    let of_one_argument: [(&str, OfOneArgument, &[f64]); 7] = [
        ("exp", libm::exp, &signed),
        ("expm1", libm::expm1, &signed),
        ("sin", libm::sin, &signed),
        ("cos", libm::cos, &signed),
        ("tan", libm::tan, &signed),
        ("log", libm::log, &positive),
        ("log1p", libm::log1p, &signed),
    ];
    let mut text = String::new();
    for (name, function, arguments) in of_one_argument {
        for &argument in arguments {
            let value = function(argument);
            if value.is_finite() {
                text.push_str(&format!("{name}\t{argument:.16e}\t{value:.16e}\n"));
            }
        }
    }
    for &base in &positive {
        for exponent in EXPONENTS {
            let value = libm::pow(base, exponent);
            if value.is_finite() {
                text.push_str(&format!(
                    "pow\t{base:.16e}\t{exponent:.16e}\t{value:.16e}\n"
                ));
            }
        }
    }
    text
}

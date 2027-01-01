//! A small calculator for arithmetic typed into the search box.

/// Longer input is not a sum, and the limit also bounds the recursion.
const MAX_LENGTH: usize = 200;

/// The value of `text` as it is shown and copied. `None` unless all of it is
/// arithmetic with at least one operation and a finite result. Knows
/// `+ - * / % ^`, parentheses, decimals and signs; `%` is the remainder. No
/// step may overflow or divide by zero, even if the end result would be finite.
pub fn evaluate(text: &str) -> Option<String> {
    if text.len() > MAX_LENGTH {
        return None;
    }
    let mut parser = Parser {
        rest: text,
        operated: false,
    };
    let value = parser.sum()?;
    let whole = parser.rest.trim_start().is_empty();
    (whole && parser.operated).then(|| format(value))
}

struct Parser<'a> {
    rest: &'a str,
    /// A binary operation was seen, so this is more than a number.
    operated: bool,
}

impl Parser<'_> {
    /// Consumes `wanted` if it comes next, after any spaces.
    fn eat(&mut self, wanted: char) -> bool {
        let rest = self.rest.trim_start().strip_prefix(wanted);
        if let Some(rest) = rest {
            self.rest = rest;
        }
        rest.is_some()
    }

    /// Like `eat`, for a binary operator.
    fn operator(&mut self, wanted: char) -> bool {
        let found = self.eat(wanted);
        self.operated |= found;
        found
    }

    fn sum(&mut self) -> Option<f64> {
        let mut value = self.product()?;
        loop {
            if self.operator('+') {
                value = add(value, self.product()?)?;
            } else if self.operator('-') {
                value = add(value, -self.product()?)?;
            } else {
                return Some(value);
            }
        }
    }

    fn product(&mut self) -> Option<f64> {
        let mut value = self.signed()?;
        loop {
            if self.operator('*') {
                value = finite(value * self.signed()?)?;
            } else if self.operator('/') {
                value = finite(value / self.signed()?)?;
            } else if self.operator('%') {
                value = finite(value % self.signed()?)?;
            } else {
                return Some(value);
            }
        }
    }

    /// A sign applies after a power: `-2^2` is -4.
    fn signed(&mut self) -> Option<f64> {
        if self.eat('-') {
            Some(-self.signed()?)
        } else if self.eat('+') {
            self.signed()
        } else {
            self.power()
        }
    }

    /// Right to left: `2^3^2` is `2^9`.
    fn power(&mut self) -> Option<f64> {
        let base = self.atom()?;
        if self.operator('^') {
            let exponent = self.signed()?;
            return finite(base.powf(exponent));
        }
        Some(base)
    }

    fn atom(&mut self) -> Option<f64> {
        if self.eat('(') {
            let value = self.sum()?;
            return self.eat(')').then_some(value);
        }
        let text = self.rest.trim_start();
        let end = text
            .find(|c: char| !c.is_ascii_digit() && c != '.')
            .unwrap_or(text.len());
        let (number, rest) = text.split_at_checked(end)?;
        self.rest = rest;
        number.parse().ok()
    }
}

/// Checked at every step: `1/(1/0)` and `(5%0)^0` would end up finite.
fn finite(value: f64) -> Option<f64> {
    value.is_finite().then_some(value)
}

/// A sum of fractions that cancels to within rounding error is zero, so that
/// `0.1+0.2-0.3` is. Whole numbers are added exactly and left alone.
fn add(a: f64, b: f64) -> Option<f64> {
    let sum = finite(a + b)?;
    let rounding = 4.0 * f64::EPSILON * a.abs().max(b.abs());
    let exact = a.fract() == 0.0 && b.fract() == 0.0;
    Some(if !exact && sum.abs() <= rounding {
        0.0
    } else {
        sum
    })
}

/// Twelve significant digits, so that `0.1+0.2` reads `0.3`. Whole numbers an
/// `f64` holds exactly are written in full.
fn format(value: f64) -> String {
    const EXACT: f64 = 9_007_199_254_740_992.0;
    if value == 0.0 {
        return "0".to_owned();
    }
    if value.fract() == 0.0 && value.abs() <= EXACT {
        return format!("{value}");
    }
    let rounded = format!("{value:.11e}").parse().unwrap_or(value);
    if (1e-9..1e15).contains(&f64::abs(rounded)) {
        format!("{rounded}")
    } else {
        format!("{rounded:e}")
    }
}

#[cfg(test)]
mod tests;

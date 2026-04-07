/// A simple calculator module for E2E testing.
pub struct Calculator {
    value: f64,
}

impl Calculator {
    /// Create a new calculator starting at zero.
    pub fn new() -> Self {
        Self { value: 0.0 }
    }

    /// Add a value.
    pub fn add(&mut self, x: f64) -> &mut Self {
        self.value += x;
        self
    }

    /// Subtract a value.
    pub fn sub(&mut self, x: f64) -> &mut Self {
        self.value -= x;
        self
    }

    /// Multiply by a value.
    pub fn mul(&mut self, x: f64) -> &mut Self {
        self.value *= x;
        self
    }

    /// Divide by a value. Returns None if divisor is zero.
    pub fn div(&mut self, x: f64) -> Option<&mut Self> {
        if x == 0.0 {
            return None;
        }
        self.value /= x;
        Some(self)
    }

    /// Get the current result.
    pub fn result(&self) -> f64 {
        self.value
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn basic_operations() {
        let mut calc = Calculator::new();
        calc.add(10.0).sub(3.0);
        assert_eq!(calc.result(), 7.0);
    }

    #[test]
    fn multiply() {
        let mut calc = Calculator::new();
        calc.add(5.0).mul(3.0);
        assert_eq!(calc.result(), 15.0);
    }
}

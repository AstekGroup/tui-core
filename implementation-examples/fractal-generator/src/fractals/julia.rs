//! Julia set fractal

use super::Fractal;
use num_complex::Complex64;

/// Julia set fractal
/// z(n+1) = z(n)^2 + c, where z(0) is the point being tested
/// and c is a fixed constant
#[derive(Clone)]
pub struct Julia {
    /// The constant c for the Julia set
    pub c: Complex64,
}

impl Default for Julia {
    fn default() -> Self {
        Self::new()
    }
}

impl Julia {
    /// Create a new Julia set with default constant
    pub fn new() -> Self {
        // Classic Julia set constant
        Self {
            c: Complex64::new(-0.7, 0.27015),
        }
    }

    /// Create a Julia set with a specific constant
    pub fn with_constant(real: f64, imag: f64) -> Self {
        Self {
            c: Complex64::new(real, imag),
        }
    }

    /// Set the constant
    pub fn set_constant(&mut self, real: f64, imag: f64) {
        self.c = Complex64::new(real, imag);
    }

    /// Get preset Julia set constants
    pub fn presets() -> Vec<(&'static str, f64, f64)> {
        vec![
            ("Classic", -0.7, 0.27015),
            ("Dendrite", 0.0, 1.0),
            ("Spiral", -0.8, 0.156),
            ("Dragon", -0.74543, 0.11301),
            ("Seahorse", -0.75, 0.11),
            ("Snowflake", -0.1, 0.651),
            ("Lightning", -0.4, 0.6),
            ("Rabbit", -0.123, 0.745),
        ]
    }
}

impl Fractal for Julia {
    fn name(&self) -> &'static str {
        "Julia Set"
    }

    fn description(&self) -> &'static str {
        "Julia set: z = z² + c (c is constant)"
    }

    fn calculate(&self, x: f64, y: f64, max_iter: u32) -> f64 {
        let mut z = Complex64::new(x, y);

        for i in 0..max_iter {
            if z.norm_sqr() > 4.0 {
                // Smooth coloring
                let log_zn = z.norm_sqr().ln() / 2.0;
                let nu = (log_zn / 2.0_f64.ln()).ln() / 2.0_f64.ln();
                return (i as f64 + 1.0 - nu) / max_iter as f64;
            }
            z = z * z + self.c;
        }

        1.0 // Inside the set
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_julia_outside() {
        let j = Julia::new();
        // Point far from set escapes quickly
        let result = j.calculate(2.0, 2.0, 100);
        assert!(result < 1.0);
    }
}

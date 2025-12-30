//! Mandelbrot set fractal

use super::Fractal;
use num_complex::Complex64;

/// Mandelbrot set fractal
/// z(n+1) = z(n)^2 + c, where c is the point being tested
pub struct Mandelbrot;

impl Fractal for Mandelbrot {
    fn name(&self) -> &'static str {
        "Mandelbrot Set"
    }

    fn description(&self) -> &'static str {
        "The classic Mandelbrot set: z = z² + c"
    }

    fn calculate(&self, x: f64, y: f64, max_iter: u32) -> f64 {
        let c = Complex64::new(x, y);
        let mut z = Complex64::new(0.0, 0.0);

        for i in 0..max_iter {
            if z.norm_sqr() > 4.0 {
                // Smooth coloring using escape time algorithm
                let log_zn = z.norm_sqr().ln() / 2.0;
                let nu = (log_zn / 2.0_f64.ln()).ln() / 2.0_f64.ln();
                return (i as f64 + 1.0 - nu) / max_iter as f64;
            }
            z = z * z + c;
        }

        1.0 // Inside the set
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_mandelbrot_inside() {
        let m = Mandelbrot;
        // Origin is inside the set
        let result = m.calculate(0.0, 0.0, 100);
        assert_eq!(result, 1.0);
    }

    #[test]
    fn test_mandelbrot_outside() {
        let m = Mandelbrot;
        // Point far from set escapes quickly
        let result = m.calculate(2.0, 2.0, 100);
        assert!(result < 1.0);
    }
}

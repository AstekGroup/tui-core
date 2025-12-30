//! Burning Ship fractal

use super::Fractal;
use num_complex::Complex64;

/// Burning Ship fractal
/// z(n+1) = (|Re(z(n))| + i|Im(z(n))|)^2 + c
pub struct BurningShip;

impl Fractal for BurningShip {
    fn name(&self) -> &'static str {
        "Burning Ship"
    }

    fn description(&self) -> &'static str {
        "Burning Ship: z = (|Re(z)| + i|Im(z)|)² + c"
    }

    fn calculate(&self, x: f64, y: f64, max_iter: u32) -> f64 {
        let c = Complex64::new(x, y);
        let mut z = Complex64::new(0.0, 0.0);

        for i in 0..max_iter {
            if z.norm_sqr() > 4.0 {
                // Smooth coloring
                let log_zn = z.norm_sqr().ln() / 2.0;
                let nu = (log_zn / 2.0_f64.ln()).ln() / 2.0_f64.ln();
                return (i as f64 + 1.0 - nu) / max_iter as f64;
            }
            // The key difference: take absolute values before squaring
            let real = z.re.abs();
            let imag = z.im.abs();
            z = Complex64::new(real, imag);
            z = z * z + c;
        }

        1.0 // Inside the set
    }
}

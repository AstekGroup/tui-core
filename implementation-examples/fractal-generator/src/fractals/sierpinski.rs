//! Sierpinski triangle/carpet fractal

use super::Fractal;

/// Sierpinski fractal (carpet variant)
pub struct Sierpinski;

impl Fractal for Sierpinski {
    fn name(&self) -> &'static str {
        "Sierpinski Carpet"
    }

    fn description(&self) -> &'static str {
        "Sierpinski carpet: recursive square pattern"
    }

    fn calculate(&self, x: f64, y: f64, max_iter: u32) -> f64 {
        // Map to 0-1 range
        let mut px = x;
        let mut py = y;

        // Ensure we're in the valid range
        if px < 0.0 || px > 1.0 || py < 0.0 || py > 1.0 {
            return 0.0; // Outside
        }

        let depth = max_iter.min(8) as usize; // Limit depth for performance

        for i in 0..depth {
            // Scale up to find position in 3x3 grid
            px *= 3.0;
            py *= 3.0;

            // Get grid position
            let grid_x = px as usize % 3;
            let grid_y = py as usize % 3;

            // Center cell is empty
            if grid_x == 1 && grid_y == 1 {
                return (i as f64 + 1.0) / depth as f64;
            }

            // Continue with fractional part
            px = px % 1.0;
            py = py % 1.0;
        }

        1.0 // Inside the fractal
    }
}

/// Sierpinski Triangle variant
pub struct SierpinskiTriangle;

impl Fractal for SierpinskiTriangle {
    fn name(&self) -> &'static str {
        "Sierpinski Triangle"
    }

    fn description(&self) -> &'static str {
        "Sierpinski triangle: recursive triangular pattern"
    }

    fn calculate(&self, x: f64, y: f64, max_iter: u32) -> f64 {
        let mut px = x;
        let mut py = y;

        // Map to triangle coordinates (0-1)
        if px < 0.0 || px > 1.0 || py < 0.0 || py > 1.0 {
            return 0.0;
        }

        let depth = max_iter.min(10) as usize;

        for i in 0..depth {
            px *= 2.0;
            py *= 2.0;

            let ix = px as usize % 2;
            let iy = py as usize % 2;

            // Bottom-right corner is empty in each subdivision
            if ix == 1 && iy == 1 {
                return (i as f64 + 1.0) / depth as f64;
            }

            px = px % 1.0;
            py = py % 1.0;
        }

        1.0
    }
}

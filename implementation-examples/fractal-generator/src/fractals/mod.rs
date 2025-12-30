//! Fractal algorithms module

mod mandelbrot;
mod julia;
mod burning_ship;
mod sierpinski;

pub use mandelbrot::Mandelbrot;
pub use julia::Julia;
pub use burning_ship::BurningShip;
pub use sierpinski::Sierpinski;

/// Common trait for all fractal types
pub trait Fractal: Send + Sync {
    /// Get the name of the fractal
    fn name(&self) -> &'static str;

    /// Calculate the escape iteration for a point
    /// Returns a value between 0.0 and 1.0 representing the "intensity"
    fn calculate(&self, x: f64, y: f64, max_iter: u32) -> f64;

    /// Get description of the fractal
    fn description(&self) -> &'static str;
}

/// Fractal type enumeration
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FractalType {
    Mandelbrot,
    Julia,
    BurningShip,
    Sierpinski,
}

impl FractalType {
    pub fn all() -> Vec<FractalType> {
        vec![
            FractalType::Mandelbrot,
            FractalType::Julia,
            FractalType::BurningShip,
            FractalType::Sierpinski,
        ]
    }

    pub fn name(&self) -> &'static str {
        match self {
            FractalType::Mandelbrot => "Mandelbrot",
            FractalType::Julia => "Julia",
            FractalType::BurningShip => "Burning Ship",
            FractalType::Sierpinski => "Sierpinski",
        }
    }

    pub fn next(&self) -> Self {
        match self {
            FractalType::Mandelbrot => FractalType::Julia,
            FractalType::Julia => FractalType::BurningShip,
            FractalType::BurningShip => FractalType::Sierpinski,
            FractalType::Sierpinski => FractalType::Mandelbrot,
        }
    }

    pub fn prev(&self) -> Self {
        match self {
            FractalType::Mandelbrot => FractalType::Sierpinski,
            FractalType::Julia => FractalType::Mandelbrot,
            FractalType::BurningShip => FractalType::Julia,
            FractalType::Sierpinski => FractalType::BurningShip,
        }
    }
}

/// Color palette for rendering fractals
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ColorPalette {
    Classic,
    Fire,
    Ocean,
    Rainbow,
    Grayscale,
    Neon,
}

impl ColorPalette {
    pub fn all() -> Vec<ColorPalette> {
        vec![
            ColorPalette::Classic,
            ColorPalette::Fire,
            ColorPalette::Ocean,
            ColorPalette::Rainbow,
            ColorPalette::Grayscale,
            ColorPalette::Neon,
        ]
    }

    pub fn name(&self) -> &'static str {
        match self {
            ColorPalette::Classic => "Classic",
            ColorPalette::Fire => "Fire",
            ColorPalette::Ocean => "Ocean",
            ColorPalette::Rainbow => "Rainbow",
            ColorPalette::Grayscale => "Grayscale",
            ColorPalette::Neon => "Neon",
        }
    }

    pub fn next(&self) -> Self {
        match self {
            ColorPalette::Classic => ColorPalette::Fire,
            ColorPalette::Fire => ColorPalette::Ocean,
            ColorPalette::Ocean => ColorPalette::Rainbow,
            ColorPalette::Rainbow => ColorPalette::Grayscale,
            ColorPalette::Grayscale => ColorPalette::Neon,
            ColorPalette::Neon => ColorPalette::Classic,
        }
    }

    pub fn prev(&self) -> Self {
        match self {
            ColorPalette::Classic => ColorPalette::Neon,
            ColorPalette::Fire => ColorPalette::Classic,
            ColorPalette::Ocean => ColorPalette::Fire,
            ColorPalette::Rainbow => ColorPalette::Ocean,
            ColorPalette::Grayscale => ColorPalette::Rainbow,
            ColorPalette::Neon => ColorPalette::Grayscale,
        }
    }

    /// Get RGB color for a given intensity (0.0 to 1.0)
    pub fn get_color(&self, intensity: f64) -> (u8, u8, u8) {
        if intensity >= 1.0 {
            return (0, 0, 0); // Inside the set - black
        }

        let t = intensity;

        match self {
            ColorPalette::Classic => {
                let r = (9.0 * (1.0 - t) * t * t * t * 255.0) as u8;
                let g = (15.0 * (1.0 - t) * (1.0 - t) * t * t * 255.0) as u8;
                let b = (8.5 * (1.0 - t) * (1.0 - t) * (1.0 - t) * t * 255.0) as u8;
                (r, g, b)
            }
            ColorPalette::Fire => {
                let r = (255.0 * t.powf(0.5)) as u8;
                let g = (255.0 * t.powf(1.5)) as u8;
                let b = (255.0 * t.powf(3.0)) as u8;
                (r, g, b)
            }
            ColorPalette::Ocean => {
                let r = (255.0 * t.powf(3.0)) as u8;
                let g = (255.0 * t.powf(1.2)) as u8;
                let b = (255.0 * t.powf(0.5)) as u8;
                (r, g, b)
            }
            ColorPalette::Rainbow => {
                let hue = t * 360.0;
                hsv_to_rgb(hue, 1.0, 1.0)
            }
            ColorPalette::Grayscale => {
                let v = (255.0 * t) as u8;
                (v, v, v)
            }
            ColorPalette::Neon => {
                let phase = t * std::f64::consts::PI * 2.0;
                let r = ((phase.sin() * 0.5 + 0.5) * 255.0) as u8;
                let g = ((phase + 2.094).sin() * 0.5 + 0.5) as f64 * 255.0;
                let b = ((phase + 4.188).sin() * 0.5 + 0.5) as f64 * 255.0;
                (r, g as u8, b as u8)
            }
        }
    }
}

/// Convert HSV to RGB
fn hsv_to_rgb(h: f64, s: f64, v: f64) -> (u8, u8, u8) {
    let c = v * s;
    let x = c * (1.0 - ((h / 60.0) % 2.0 - 1.0).abs());
    let m = v - c;

    let (r, g, b) = if h < 60.0 {
        (c, x, 0.0)
    } else if h < 120.0 {
        (x, c, 0.0)
    } else if h < 180.0 {
        (0.0, c, x)
    } else if h < 240.0 {
        (0.0, x, c)
    } else if h < 300.0 {
        (x, 0.0, c)
    } else {
        (c, 0.0, x)
    };

    (
        ((r + m) * 255.0) as u8,
        ((g + m) * 255.0) as u8,
        ((b + m) * 255.0) as u8,
    )
}

/// Viewport for fractal rendering
#[derive(Debug, Clone, Copy)]
pub struct Viewport {
    pub center_x: f64,
    pub center_y: f64,
    pub zoom: f64,
}

impl Default for Viewport {
    fn default() -> Self {
        Self {
            center_x: -0.5,
            center_y: 0.0,
            zoom: 1.0,
        }
    }
}

impl Viewport {
    /// Create a new viewport for a specific fractal type
    pub fn for_fractal(fractal_type: FractalType) -> Self {
        match fractal_type {
            FractalType::Mandelbrot => Self {
                center_x: -0.5,
                center_y: 0.0,
                zoom: 1.0,
            },
            FractalType::Julia => Self {
                center_x: 0.0,
                center_y: 0.0,
                zoom: 1.0,
            },
            FractalType::BurningShip => Self {
                center_x: -0.4,
                center_y: -0.5,
                zoom: 1.0,
            },
            FractalType::Sierpinski => Self {
                center_x: 0.5,
                center_y: 0.5,
                zoom: 0.5,
            },
        }
    }

    /// Pan the viewport
    pub fn pan(&mut self, dx: f64, dy: f64) {
        let scale = 0.1 / self.zoom;
        self.center_x += dx * scale;
        self.center_y += dy * scale;
    }

    /// Zoom in
    pub fn zoom_in(&mut self) {
        self.zoom *= 1.5;
    }

    /// Zoom out
    pub fn zoom_out(&mut self) {
        self.zoom /= 1.5;
        if self.zoom < 0.1 {
            self.zoom = 0.1;
        }
    }

    /// Reset to default for fractal type
    pub fn reset(&mut self, fractal_type: FractalType) {
        *self = Self::for_fractal(fractal_type);
    }

    /// Convert screen coordinates to complex plane coordinates
    pub fn screen_to_complex(&self, x: usize, y: usize, width: usize, height: usize) -> (f64, f64) {
        let aspect = width as f64 / height as f64;
        let scale = 2.0 / self.zoom;

        let real = self.center_x + (x as f64 / width as f64 - 0.5) * scale * aspect;
        let imag = self.center_y + (y as f64 / height as f64 - 0.5) * scale;

        (real, imag)
    }
}

//! Fractal canvas component for rendering fractals using Unicode braille characters

use rayon::prelude::*;
use ratatui::prelude::*;
use ratatui::widgets::{Block, Borders, Widget};

use crate::fractals::{
    BurningShip, ColorPalette, Fractal, FractalType, Julia, Mandelbrot, Sierpinski, Viewport,
};

/// Braille character patterns for 2x4 dot grid
/// Each braille character represents a 2x4 pixel grid
const BRAILLE_OFFSET: u32 = 0x2800;

/// Fractal canvas component
pub struct FractalCanvas {
    /// Current fractal type
    pub fractal_type: FractalType,
    /// Julia set (for Julia fractal)
    pub julia: Julia,
    /// Viewport settings
    pub viewport: Viewport,
    /// Color palette
    pub palette: ColorPalette,
    /// Maximum iterations
    pub max_iter: u32,
    /// Cached render buffer
    buffer: Vec<Vec<f64>>,
    /// Buffer dimensions
    buffer_width: usize,
    buffer_height: usize,
    /// Needs re-render
    dirty: bool,
    /// Is focused
    pub focused: bool,
}

impl Default for FractalCanvas {
    fn default() -> Self {
        Self::new()
    }
}

impl FractalCanvas {
    /// Create a new fractal canvas
    pub fn new() -> Self {
        Self {
            fractal_type: FractalType::Mandelbrot,
            julia: Julia::new(),
            viewport: Viewport::default(),
            palette: ColorPalette::Classic,
            max_iter: 100,
            buffer: Vec::new(),
            buffer_width: 0,
            buffer_height: 0,
            dirty: true,
            focused: true,
        }
    }

    /// Set fractal type
    pub fn set_fractal_type(&mut self, fractal_type: FractalType) {
        self.fractal_type = fractal_type;
        self.viewport = Viewport::for_fractal(fractal_type);
        self.dirty = true;
    }

    /// Set color palette
    pub fn set_palette(&mut self, palette: ColorPalette) {
        self.palette = palette;
        // No need to recalculate, just re-render colors
    }

    /// Set max iterations
    pub fn set_max_iter(&mut self, max_iter: u32) {
        self.max_iter = max_iter.clamp(10, 1000);
        self.dirty = true;
    }

    /// Pan the viewport
    pub fn pan(&mut self, dx: f64, dy: f64) {
        self.viewport.pan(dx, dy);
        self.dirty = true;
    }

    /// Zoom in
    pub fn zoom_in(&mut self) {
        self.viewport.zoom_in();
        self.dirty = true;
    }

    /// Zoom out
    pub fn zoom_out(&mut self) {
        self.viewport.zoom_out();
        self.dirty = true;
    }

    /// Reset viewport
    pub fn reset(&mut self) {
        self.viewport.reset(self.fractal_type);
        self.dirty = true;
    }

    /// Change Julia set constant
    pub fn set_julia_constant(&mut self, real: f64, imag: f64) {
        self.julia.set_constant(real, imag);
        if self.fractal_type == FractalType::Julia {
            self.dirty = true;
        }
    }

    /// Next Julia preset
    pub fn next_julia_preset(&mut self) {
        let presets = Julia::presets();
        let current_c = (self.julia.c.re, self.julia.c.im);

        let mut next_idx = 0;
        for (i, (_, r, im)) in presets.iter().enumerate() {
            if (current_c.0 - r).abs() < 0.001 && (current_c.1 - im).abs() < 0.001 {
                next_idx = (i + 1) % presets.len();
                break;
            }
        }

        let (_, r, im) = presets[next_idx];
        self.set_julia_constant(r, im);
    }

    /// Mark as needing re-render
    pub fn mark_dirty(&mut self) {
        self.dirty = true;
    }

    /// Calculate the fractal for the given dimensions
    fn calculate(&mut self, width: usize, height: usize) {
        // Each character is 2x4 pixels for braille
        let pixel_width = width * 2;
        let pixel_height = height * 4;

        // Resize buffer if needed
        if self.buffer_width != pixel_width || self.buffer_height != pixel_height {
            self.buffer = vec![vec![0.0; pixel_width]; pixel_height];
            self.buffer_width = pixel_width;
            self.buffer_height = pixel_height;
        }

        // Get the fractal calculator
        let fractal: Box<dyn Fractal> = match self.fractal_type {
            FractalType::Mandelbrot => Box::new(Mandelbrot),
            FractalType::Julia => Box::new(self.julia.clone()),
            FractalType::BurningShip => Box::new(BurningShip),
            FractalType::Sierpinski => Box::new(Sierpinski),
        };

        let viewport = self.viewport;
        let max_iter = self.max_iter;
        let pw = pixel_width;
        let ph = pixel_height;

        // Parallel calculation using rayon
        self.buffer.par_iter_mut().enumerate().for_each(|(y, row)| {
            for x in 0..pw {
                let (real, imag) = viewport.screen_to_complex(x, y, pw, ph);
                row[x] = fractal.calculate(real, imag, max_iter);
            }
        });

        self.dirty = false;
    }

    /// Render the fractal to a buffer of styled strings
    fn render_to_buffer(&self, width: usize, height: usize) -> Vec<Vec<(char, Color)>> {
        let mut result = vec![vec![(' ', Color::Black); width]; height];

        for cy in 0..height {
            for cx in 0..width {
                // Each character represents a 2x4 braille grid
                let mut braille_pattern: u8 = 0;
                let mut total_intensity = 0.0;
                let mut count = 0;

                // Sample the 2x4 grid for this character
                for dy in 0..4 {
                    for dx in 0..2 {
                        let px = cx * 2 + dx;
                        let py = cy * 4 + dy;

                        if py < self.buffer_height && px < self.buffer_width {
                            let intensity = self.buffer[py][px];
                            total_intensity += intensity;
                            count += 1;

                            // Set braille dot if intensity is high enough
                            if intensity > 0.5 {
                                // Braille dot positions:
                                // 0 3
                                // 1 4
                                // 2 5
                                // 6 7
                                let bit = match (dx, dy) {
                                    (0, 0) => 0,
                                    (0, 1) => 1,
                                    (0, 2) => 2,
                                    (0, 3) => 6,
                                    (1, 0) => 3,
                                    (1, 1) => 4,
                                    (1, 2) => 5,
                                    (1, 3) => 7,
                                    _ => 0,
                                };
                                braille_pattern |= 1 << bit;
                            }
                        }
                    }
                }

                let avg_intensity = if count > 0 {
                    total_intensity / count as f64
                } else {
                    0.0
                };

                let c = char::from_u32(BRAILLE_OFFSET + braille_pattern as u32).unwrap_or(' ');
                let (r, g, b) = self.palette.get_color(avg_intensity);
                let color = Color::Rgb(r, g, b);

                result[cy][cx] = (c, color);
            }
        }

        result
    }

    /// Get the fractal's current description
    pub fn description(&self) -> String {
        match self.fractal_type {
            FractalType::Mandelbrot => "Mandelbrot: z = z² + c".to_string(),
            FractalType::Julia => {
                format!("Julia: c = {:.3} + {:.3}i", self.julia.c.re, self.julia.c.im)
            }
            FractalType::BurningShip => "Burning Ship: z = (|Re(z)| + i|Im(z)|)² + c".to_string(),
            FractalType::Sierpinski => "Sierpinski Carpet".to_string(),
        }
    }
}

impl Widget for &mut FractalCanvas {
    fn render(self, area: Rect, buf: &mut Buffer) {
        let border_color = if self.focused {
            Color::Cyan
        } else {
            Color::DarkGray
        };

        let block = Block::default()
            .title(format!(" {} ", self.fractal_type.name()))
            .title_style(Style::default().fg(Color::Cyan).bold())
            .borders(Borders::ALL)
            .border_style(Style::default().fg(border_color));

        let inner = block.inner(area);
        block.render(area, buf);

        if inner.width < 4 || inner.height < 2 {
            return;
        }

        let width = inner.width as usize;
        let height = inner.height as usize;

        // Recalculate if dirty or size changed
        if self.dirty || self.buffer_width != width * 2 || self.buffer_height != height * 4 {
            self.calculate(width, height);
        }

        // Render the fractal
        let rendered = self.render_to_buffer(width, height);

        for (y, row) in rendered.iter().enumerate() {
            for (x, (c, color)) in row.iter().enumerate() {
                let cell_x = inner.x + x as u16;
                let cell_y = inner.y + y as u16;

                if cell_x < inner.x + inner.width && cell_y < inner.y + inner.height {
                    if let Some(cell) = buf.cell_mut((cell_x, cell_y)) {
                        cell.set_char(*c).set_fg(*color);
                    }
                }
            }
        }
    }
}

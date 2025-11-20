pub struct Framebuffer {
    pub width: usize,
    pub height: usize,
    buffer: Vec<u32>,
    zbuffer: Vec<f32>,
    background_color: u32,
}

impl Framebuffer {
    pub fn new(width: usize, height: usize) -> Self {
        Framebuffer {
            width,
            height,
            buffer: vec![0x000000; width * height],
            zbuffer: vec![f32::INFINITY; width * height],
            background_color: 0x000000, 
        }
    }

    pub fn clear(&mut self) {
        self.buffer.fill(self.background_color);
        self.zbuffer.fill(f32::INFINITY);
    }

    pub fn set_background_color(&mut self, color: u32) {
        self.background_color = color;
    }

    #[inline]
    pub fn get_depth(&self, index: usize) -> f32 {
        if index < self.zbuffer.len() {
            self.zbuffer[index]
        } else {
            f32::INFINITY
        }
    }

    #[inline]
    pub fn set_pixel(&mut self, x: usize, y: usize, color: u32, depth: f32) {
        if x >= self.width || y >= self.height {
            return;
        }

        let index = y * self.width + x;
        
        if depth < self.zbuffer[index] {
            self.buffer[index] = color;
            self.zbuffer[index] = depth;
        }
    }

    #[inline]
    pub fn set_pixel_unchecked(&mut self, index: usize, color: u32, depth: f32) {
        if index < self.buffer.len() && depth < self.zbuffer[index] {
            self.buffer[index] = color;
            self.zbuffer[index] = depth;
        }
    }

    pub fn get_buffer(&self) -> &[u32] {
        &self.buffer
    }

    pub fn point(&mut self, x: i32, y: i32, color: u32, depth: f32) {
        if x >= 0 && y >= 0 && (x as usize) < self.width && (y as usize) < self.height {
            self.set_pixel(x as usize, y as usize, color, depth);
        }
    }

    pub fn rgb_to_u32(r: f32, g: f32, b: f32) -> u32 {
        let r = (r.clamp(0.0, 1.0) * 255.0) as u32;
        let g = (g.clamp(0.0, 1.0) * 255.0) as u32;
        let b = (b.clamp(0.0, 1.0) * 255.0) as u32;
        (r << 16) | (g << 8) | b
    }
}
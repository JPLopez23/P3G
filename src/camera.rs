use nalgebra_glm::Vec3;
use minifb::{Key, Window};

pub struct Camera {
    pub eye: Vec3,
    pub center: Vec3,
    pub up: Vec3,
}

impl Camera {
    pub fn new(eye: Vec3, center: Vec3, up: Vec3) -> Self {
        Camera { eye, center, up }
    }

    pub fn handle_input(&mut self, window: &Window) {
        let move_speed = 0.15;
        let rotation_speed = 0.05;

        if window.is_key_down(Key::W) {
            let forward = (self.center - self.eye).normalize();
            let flat_forward = Vec3::new(forward.x, 0.0, forward.z).normalize();
            self.eye += flat_forward * move_speed;
            self.center += flat_forward * move_speed;
        }
        if window.is_key_down(Key::S) {
            let forward = (self.center - self.eye).normalize();
            let flat_forward = Vec3::new(forward.x, 0.0, forward.z).normalize();
            self.eye -= flat_forward * move_speed;
            self.center -= flat_forward * move_speed;
        }
        if window.is_key_down(Key::A) {
            let forward = (self.center - self.eye).normalize();
            let right = forward.cross(&self.up).normalize();
            self.eye -= right * move_speed;
            self.center -= right * move_speed;
        }
        if window.is_key_down(Key::D) {
            let forward = (self.center - self.eye).normalize();
            let right = forward.cross(&self.up).normalize();
            self.eye += right * move_speed;
            self.center += right * move_speed;
        }

        if window.is_key_down(Key::Left) {
            self.orbit(rotation_speed, 0.0);
        }
        if window.is_key_down(Key::Right) {
            self.orbit(-rotation_speed, 0.0);
        }
        if window.is_key_down(Key::Up) {
            self.orbit(0.0, rotation_speed);
        }
        if window.is_key_down(Key::Down) {
            self.orbit(0.0, -rotation_speed);
        }
    }

    pub fn handle_input_with_3d(&mut self, window: &Window, mode_3d: bool) {
        let move_speed = 0.15;
        let rotation_speed = 0.05;

        if mode_3d {
            if window.is_key_down(Key::W) {
                let forward = (self.center - self.eye).normalize();
                self.eye += forward * move_speed;
                self.center += forward * move_speed;
            }
            if window.is_key_down(Key::S) {
                let forward = (self.center - self.eye).normalize();
                self.eye -= forward * move_speed;
                self.center -= forward * move_speed;
            }
            if window.is_key_down(Key::A) {
                let forward = (self.center - self.eye).normalize();
                let right = forward.cross(&self.up).normalize();
                self.eye -= right * move_speed;
                self.center -= right * move_speed;
            }
            if window.is_key_down(Key::D) {
                let forward = (self.center - self.eye).normalize();
                let right = forward.cross(&self.up).normalize();
                self.eye += right * move_speed;
                self.center += right * move_speed;
            }
            
            if window.is_key_down(Key::Q) {
                self.eye.y += move_speed;
                self.center.y += move_speed;
            }
            if window.is_key_down(Key::E) {
                self.eye.y -= move_speed;
                self.center.y -= move_speed;
            }
        } else {
            if window.is_key_down(Key::W) {
                let forward = (self.center - self.eye).normalize();
                let flat_forward = Vec3::new(forward.x, 0.0, forward.z).normalize();
                self.eye += flat_forward * move_speed;
                self.center += flat_forward * move_speed;
            }
            if window.is_key_down(Key::S) {
                let forward = (self.center - self.eye).normalize();
                let flat_forward = Vec3::new(forward.x, 0.0, forward.z).normalize();
                self.eye -= flat_forward * move_speed;
                self.center -= flat_forward * move_speed;
            }
            if window.is_key_down(Key::A) {
                let forward = (self.center - self.eye).normalize();
                let right = forward.cross(&self.up).normalize();
                self.eye -= right * move_speed;
                self.center -= right * move_speed;
            }
            if window.is_key_down(Key::D) {
                let forward = (self.center - self.eye).normalize();
                let right = forward.cross(&self.up).normalize();
                self.eye += right * move_speed;
                self.center += right * move_speed;
            }
        }

        if window.is_key_down(Key::Left) {
            self.orbit(rotation_speed, 0.0);
        }
        if window.is_key_down(Key::Right) {
            self.orbit(-rotation_speed, 0.0);
        }
        if window.is_key_down(Key::Up) {
            self.orbit(0.0, rotation_speed);
        }
        if window.is_key_down(Key::Down) {
            self.orbit(0.0, -rotation_speed);
        }
    }

    fn orbit(&mut self, yaw: f32, pitch: f32) {
        let radius = (self.eye - self.center).magnitude();
        let current_yaw = self.eye.z.atan2(self.eye.x);
        let current_pitch = (self.eye.y / radius).asin();

        let new_yaw = current_yaw + yaw;
        let new_pitch = (current_pitch + pitch).clamp(-1.5, 1.5);

        self.eye.x = self.center.x + radius * new_pitch.cos() * new_yaw.cos();
        self.eye.y = self.center.y + radius * new_pitch.sin();
        self.eye.z = self.center.z + radius * new_pitch.cos() * new_yaw.sin();
    }
}
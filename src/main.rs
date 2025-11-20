use nalgebra_glm::{Vec3, Vec4, Mat4};
use minifb::{Key, Window, WindowOptions};
use std::time::Instant;
use std::f32::consts::PI;

mod framebuffer;
mod shaders;
mod obj;
mod camera;
mod vertex;
mod fragment;
mod rings;
mod spaceship;

use framebuffer::Framebuffer;
use vertex::{vertex_shader, Vertex, Uniforms};
use fragment::{fragment_shader, FragmentShader};
use camera::Camera;
use obj::Obj;
use spaceship::Spaceship;

const WIDTH: usize = 960;
const HEIGHT: usize = 720;
const ASPECT_RATIO: f32 = WIDTH as f32 / HEIGHT as f32;

struct CelestialBody {
    name: String,
    position: Vec3,
    scale: f32,
    rotation: Vec3,
    rotation_speed: f32,
    orbit_radius: f32,
    orbit_speed: f32,
    orbit_angle: f32,
    shader: FragmentShader,
}

impl CelestialBody {
    fn new(
        name: &str,
        orbit_radius: f32,
        orbit_speed: f32,
        scale: f32,
        rotation_speed: f32,
        shader: FragmentShader,
    ) -> Self {
        CelestialBody {
            name: name.to_string(),
            position: Vec3::new(orbit_radius, 0.0, 0.0),
            scale,
            rotation: Vec3::new(0.0, 0.0, 0.0),
            rotation_speed,
            orbit_radius,
            orbit_speed,
            orbit_angle: 0.0,
            shader,
        }
    }

    fn update(&mut self, delta_time: f32) {
        self.orbit_angle += self.orbit_speed * delta_time;
        self.position.x = self.orbit_radius * self.orbit_angle.cos();
        self.position.z = self.orbit_radius * self.orbit_angle.sin();
        self.rotation.y += self.rotation_speed * delta_time;
    }
}

fn create_model_matrix(translation: Vec3, scale: f32, rotation: Vec3) -> Mat4 {
    let translation_matrix = nalgebra_glm::translate(&Mat4::identity(), &translation);
    let scale_matrix = nalgebra_glm::scale(&Mat4::identity(), &Vec3::new(scale, scale, scale));
    
    let rotation_y = nalgebra_glm::rotate(&Mat4::identity(), rotation.y, &Vec3::y_axis());
    
    translation_matrix * rotation_y * scale_matrix
}

fn create_view_matrix(eye: Vec3, center: Vec3, up: Vec3) -> Mat4 {
    nalgebra_glm::look_at(&eye, &center, &up)
}

fn create_perspective_matrix(fov: f32, aspect: f32, near: f32, far: f32) -> Mat4 {
    nalgebra_glm::perspective(fov, aspect, near, far)
}

fn create_viewport_matrix(width: f32, height: f32) -> Mat4 {
    Mat4::new(
        width / 2.0, 0.0, 0.0, width / 2.0,
        0.0, -height / 2.0, 0.0, height / 2.0,
        0.0, 0.0, 1.0, 0.0,
        0.0, 0.0, 0.0, 1.0
    )
}

fn render(
    framebuffer: &mut Framebuffer, 
    uniforms: &Uniforms, 
    vertex_array: &[Vertex], 
    shader: FragmentShader,
    lod_skip: usize,
) {
    let mut transformed_vertices = Vec::with_capacity(vertex_array.len());
    for vertex in vertex_array {
        let transformed = vertex_shader(vertex, uniforms);
        transformed_vertices.push(transformed);
    }

    let triangles_count = transformed_vertices.len() / 3;
    
    for i in (0..triangles_count).step_by(lod_skip.max(1)) {
        let base = i * 3;
        if base + 2 < transformed_vertices.len() {
            let v0 = &transformed_vertices[base];
            let v1 = &transformed_vertices[base + 1];
            let v2 = &transformed_vertices[base + 2];
            
            let edge1_x = v1.position.x - v0.position.x;
            let edge1_y = v1.position.y - v0.position.y;
            let edge2_x = v2.position.x - v0.position.x;
            let edge2_y = v2.position.y - v0.position.y;
            let cross = edge1_x * edge2_y - edge1_y * edge2_x;
            
            if cross >= 0.0 {
                continue;
            }
            
            let min_x = v0.position.x.min(v1.position.x).min(v2.position.x);
            let max_x = v0.position.x.max(v1.position.x).max(v2.position.x);
            let min_y = v0.position.y.min(v1.position.y).min(v2.position.y);
            let max_y = v0.position.y.max(v1.position.y).max(v2.position.y);
            
            if max_x < 0.0 || min_x >= WIDTH as f32 || 
               max_y < 0.0 || min_y >= HEIGHT as f32 {
                continue;
            }
            
            if v0.position.z > 0.999 && v1.position.z > 0.999 && v2.position.z > 0.999 {
                continue;
            }
            
            let tri = [v0.clone(), v1.clone(), v2.clone()];
            fragment_shader(framebuffer, &tri, uniforms, shader);
        }
    }
}

fn draw_orbit(
    framebuffer: &mut Framebuffer,
    uniforms: &Uniforms,
    radius: f32,
) {
    let color = 0x404040;
    let segments = 24;
    
    for i in 0..segments {
        let angle1 = (i as f32 / segments as f32) * 2.0 * PI;
        let angle2 = ((i + 1) as f32 / segments as f32) * 2.0 * PI;
        
        let p1 = Vec3::new(radius * angle1.cos(), 0.0, radius * angle1.sin());
        let p2 = Vec3::new(radius * angle2.cos(), 0.0, radius * angle2.sin());
        
        let p1_4 = uniforms.viewport_matrix * uniforms.projection_matrix * 
                   uniforms.view_matrix * Vec4::new(p1.x, p1.y, p1.z, 1.0);
        let p2_4 = uniforms.viewport_matrix * uniforms.projection_matrix * 
                   uniforms.view_matrix * Vec4::new(p2.x, p2.y, p2.z, 1.0);
        
        if p1_4.w > 0.0 && p2_4.w > 0.0 {
            let p1_screen = Vec3::new(p1_4.x / p1_4.w, p1_4.y / p1_4.w, p1_4.z / p1_4.w);
            let p2_screen = Vec3::new(p2_4.x / p2_4.w, p2_4.y / p2_4.w, p2_4.z / p2_4.w);
            
            draw_line(framebuffer, p1_screen, p2_screen, color);
        }
    }
}

fn draw_line(framebuffer: &mut Framebuffer, p1: Vec3, p2: Vec3, color: u32) {
    let x1 = p1.x as i32;
    let y1 = p1.y as i32;
    let x2 = p2.x as i32;
    let y2 = p2.y as i32;
    
    let dx = (x2 - x1).abs();
    let dy = (y2 - y1).abs();
    let sx = if x1 < x2 { 1 } else { -1 };
    let sy = if y1 < y2 { 1 } else { -1 };
    let mut err = dx - dy;
    
    let mut x = x1;
    let mut y = y1;
    
    loop {
        if x >= 0 && x < WIDTH as i32 && y >= 0 && y < HEIGHT as i32 {
            framebuffer.set_pixel(x as usize, y as usize, color, 0.0);
        }
        
        if x == x2 && y == y2 { break; }
        
        let e2 = 2 * err;
        if e2 > -dy {
            err -= dy;
            x += sx;
        }
        if e2 < dx {
            err += dx;
            y += sy;
        }
    }
}

fn render_skybox(framebuffer: &mut Framebuffer, time: f32) {
    let seed = 12345;
    let far_depth = 999.0; 
    
    for i in 0..800 {
        let x = ((i * 7919 + seed) % (WIDTH as i32)) as usize;
        let y = ((i * 8191 + seed * 2) % (HEIGHT as i32)) as usize;
        
        if x >= WIDTH || y >= HEIGHT {
            continue;
        }
        
        let brightness = ((i as f32 * 0.1 + time * 0.05).sin() * 0.5 + 0.5) * 0.5 + 0.5;
        let color_val = (brightness * 255.0) as u32;
        let color = (color_val << 16) | (color_val << 8) | color_val;
        
        let index = y * WIDTH + x;
        if index < framebuffer.width * framebuffer.height {
            framebuffer.set_pixel_unchecked(index, color, far_depth);
        }
    }
    
    for i in 0..200 {
        let x = ((i * 5479 + seed * 3) % (WIDTH as i32)) as usize;
        let y = ((i * 6151 + seed * 4) % (HEIGHT as i32)) as usize;
        
        if x >= WIDTH || y >= HEIGHT {
            continue;
        }
        
        let star_type = i % 3;
        let brightness_mod = ((i as f32 * 0.05 + time * 0.1).sin() * 0.5 + 0.5) * 0.3 + 0.7;
        
        let base_color = match star_type {
            0 => (255, 255, 255),
            1 => (255, 221, 170),
            _ => (170, 221, 255),
        };
        
        let r = ((base_color.0 as f32 * brightness_mod) as u32).min(255);
        let g = ((base_color.1 as f32 * brightness_mod) as u32).min(255);
        let b = ((base_color.2 as f32 * brightness_mod) as u32).min(255);
        let color = (r << 16) | (g << 8) | b;
        
        let index = y * WIDTH + x;
        if index < framebuffer.width * framebuffer.height {
            framebuffer.set_pixel_unchecked(index, color, far_depth);
            
            if i % 5 == 0 && x + 1 < WIDTH && y + 1 < HEIGHT {
                if index + 1 < framebuffer.width * framebuffer.height {
                    framebuffer.set_pixel_unchecked(index + 1, color, far_depth);
                }
                if index + WIDTH < framebuffer.width * framebuffer.height {
                    framebuffer.set_pixel_unchecked(index + WIDTH, color, far_depth);
                }
                if index + WIDTH + 1 < framebuffer.width * framebuffer.height {
                    framebuffer.set_pixel_unchecked(index + WIDTH + 1, color, far_depth);
                }
            }
            
            if i % 15 == 0 {
                if x > 0 && index >= 1 {
                    framebuffer.set_pixel_unchecked(index - 1, color, far_depth);
                }
                if y > 0 && index >= WIDTH {
                    framebuffer.set_pixel_unchecked(index - WIDTH, color, far_depth);
                }
            }
        }
    }
}

fn check_collision(camera_pos: Vec3, body_pos: Vec3, body_radius: f32) -> bool {
    let distance = (camera_pos - body_pos).magnitude();
    distance < body_radius + 1.0
}

fn is_visible(position: Vec3, camera_eye: Vec3, max_distance: f32) -> bool {
    (position - camera_eye).magnitude() < max_distance
}

fn main() {
    let mut window = Window::new(
        "Sistema Solar - Primera Persona [960x720]",
        WIDTH,
        HEIGHT,
        WindowOptions::default(),
    ).unwrap();

    window.limit_update_rate(Some(std::time::Duration::from_micros(16600)));

    let mut framebuffer = Framebuffer::new(WIDTH, HEIGHT);
    framebuffer.set_background_color(0x000510);
    
    let obj = Obj::load("assets/sphere.obj").expect("❌ Error: No se encontró sphere.obj");
    let vertex_arrays = obj.get_vertex_array();
    
    println!("✅ Esfera: {} vértices", vertex_arrays.len());
    
    let mut spaceship = match Spaceship::new("assets/Modelo3D.obj") {
        Ok(ship) => {
            println!("🚀 Nave: {} vértices", ship.get_vertices().len());
            Some(ship)
        },
        Err(_) => {
            println!("⚠️  Sin nave (Modelo3D.obj no encontrado)");
            None
        }
    };

    let mut bodies = vec![
        CelestialBody::new("Sol", 0.0, 0.0, 2.0, 0.05, FragmentShader::Sun),
        CelestialBody::new("Mercurio", 6.0, 0.8, 0.5, 0.5, FragmentShader::Moon),
        CelestialBody::new("Venus", 9.0, 0.6, 0.7, 0.35, FragmentShader::CloudPlanet),
        CelestialBody::new("Tierra", 13.0, 0.5, 0.75, 0.3, FragmentShader::RockyPlanet),
        CelestialBody::new("Marte", 17.0, 0.4, 0.6, 0.32, FragmentShader::LavaPlanet),
        CelestialBody::new("Júpiter", 23.0, 0.25, 1.5, 0.4, FragmentShader::GasGiant),
        CelestialBody::new("Saturno", 29.0, 0.18, 1.3, 0.35, FragmentShader::IcePlanet),
        CelestialBody::new("Urano", 35.0, 0.12, 1.0, 0.28, FragmentShader::CloudPlanet),
    ];

    let mut camera = Camera::new(
        Vec3::new(0.0, 5.0, 50.0),
        Vec3::new(0.0, 0.0, 0.0),
        Vec3::new(0.0, 1.0, 0.0)
    );

    let fov = 60.0 * PI / 180.0;
    let projection_matrix = create_perspective_matrix(fov, ASPECT_RATIO, 0.1, 150.0);
    let viewport_matrix = create_viewport_matrix(WIDTH as f32, HEIGHT as f32);

    let start_time = Instant::now();
    let mut last_frame_time = start_time;
    let mut show_orbits = true;
    let mut camera_mode_3d = true;
    let mut frame_count = 0;
    let mut fps_timer = Instant::now();
    let mut first_person_mode = false;
    let mut is_teleporting = false;  

    println!("\n=== CONTROLES ===");
    println!("WASD: Mover");
    println!("Q/E: Arriba/Abajo");
    println!("Flechas: Rotar cámara");
    println!("1-8: TELETRANSPORTE a planetas (INSTANTÁNEO)");
    println!("F: Primera Persona ON/OFF");
    println!("O: Órbitas ON/OFF");
    println!("M: Modo 3D ON/OFF");
    println!("ESC: Salir\n");

    while window.is_open() && !window.is_key_down(Key::Escape) {
        let current_time = Instant::now();
        let delta_time = (current_time - last_frame_time).as_secs_f32().min(0.1);
        last_frame_time = current_time;
        let time = (current_time - start_time).as_secs_f32();

        frame_count += 1;
        if fps_timer.elapsed().as_secs() >= 1 {
            let close_count = bodies.iter()
                .filter(|b| {
                    let dist = (b.position - camera.eye).magnitude();
                    dist < 15.0
                })
                .count();
            
            let render_count = if close_count > 0 {
                close_count 
            } else {
                bodies.iter().filter(|b| (b.position - camera.eye).magnitude() < 60.0).count()
            };
            
            println!("FPS: {} | Planetas renderizados: {} | Modo: {}", 
                frame_count, 
                render_count,
                if first_person_mode { "Primera Persona" } else { "Tercera Persona" }
            );
            frame_count = 0;
            fps_timer = Instant::now();
        }

        if window.is_key_pressed(Key::F, minifb::KeyRepeat::No) {
            first_person_mode = !first_person_mode;
            println!("🎮 Modo: {}", if first_person_mode { "Primera Persona" } else { "Tercera Persona" });
        }

        let mut teleport_target: Option<usize> = None;
        
        if window.is_key_pressed(Key::Key1, minifb::KeyRepeat::No) { teleport_target = Some(0); }
        if window.is_key_pressed(Key::Key2, minifb::KeyRepeat::No) { teleport_target = Some(1); }
        if window.is_key_pressed(Key::Key3, minifb::KeyRepeat::No) { teleport_target = Some(2); }
        if window.is_key_pressed(Key::Key4, minifb::KeyRepeat::No) { teleport_target = Some(3); }
        if window.is_key_pressed(Key::Key5, minifb::KeyRepeat::No) { teleport_target = Some(4); }
        if window.is_key_pressed(Key::Key6, minifb::KeyRepeat::No) { teleport_target = Some(5); }
        if window.is_key_pressed(Key::Key7, minifb::KeyRepeat::No) { teleport_target = Some(6); }
        if window.is_key_pressed(Key::Key8, minifb::KeyRepeat::No) { teleport_target = Some(7); }

        if let Some(target_idx) = teleport_target {
            if target_idx < bodies.len() {
                let target_pos = bodies[target_idx].position;
                let safe_distance = bodies[target_idx].scale * 12.0;
                let offset = Vec3::new(safe_distance * 0.4, safe_distance * 0.3, safe_distance * 0.8);
                camera.eye = target_pos + offset;
                camera.center = target_pos;
                
                is_teleporting = true;
                println!("⚡ TELETRANSPORTE → {}", bodies[target_idx].name);
            }
        }

        if window.is_key_pressed(Key::O, minifb::KeyRepeat::No) {
            show_orbits = !show_orbits;
            println!("Órbitas: {}", if show_orbits { "ON" } else { "OFF" });
        }

        if window.is_key_pressed(Key::M, minifb::KeyRepeat::No) {
            camera_mode_3d = !camera_mode_3d;
            println!("Modo 3D: {}", if camera_mode_3d { "ON" } else { "OFF" });
        }

        let old_pos = camera.eye;
        camera.handle_input_with_3d(&window, camera_mode_3d);
        
        let mut collision = false;
        for body in &bodies {
            if check_collision(camera.eye, body.position, body.scale) {
                collision = true;
                break;
            }
        }
        
        if collision {
            camera.eye = old_pos;
        }

        for body in &mut bodies {
            body.update(delta_time);
        }

        framebuffer.clear();
        
        if is_teleporting {
            render_skybox(&mut framebuffer, time);
            window.update_with_buffer(framebuffer.get_buffer(), WIDTH, HEIGHT).unwrap();
            is_teleporting = false;  
            continue;
        }
        
        render_skybox(&mut framebuffer, time);

        let view_matrix = create_view_matrix(camera.eye, camera.center, camera.up);

        if let Some(ref mut ship) = spaceship {
            if first_person_mode {
                let forward = (camera.center - camera.eye).normalize();
                ship.position = camera.eye + forward * 2.0;
                ship.rotation.y = forward.z.atan2(forward.x);
                ship.rotation.x = forward.y * 0.2;
                ship.scale = 0.3;
            } else {
                ship.follow_camera(camera.eye, camera.center);
            }
            
            let ship_model = create_model_matrix(
                ship.position,
                ship.scale,
                ship.rotation
            );
            
            let ship_uniforms = Uniforms {
                model_matrix: ship_model,
                view_matrix,
                projection_matrix,
                viewport_matrix,
                time,
            };
            
            render(&mut framebuffer, &ship_uniforms, ship.get_vertices(), FragmentShader::Spaceship, 1);
        }

        if show_orbits {
            let uniforms = Uniforms {
                model_matrix: Mat4::identity(),
                view_matrix,
                projection_matrix,
                viewport_matrix,
                time,
            };
            
            for body in &bodies {
                if body.orbit_radius > 0.1 {
                    draw_orbit(&mut framebuffer, &uniforms, body.orbit_radius);
                }
            }
        }

        let mut planets_to_render: Vec<(usize, f32)> = bodies.iter()
            .enumerate()
            .filter_map(|(idx, body)| {
                let distance = (body.position - camera.eye).magnitude();
                
                if distance < 15.0 {
                    return Some((idx, distance));
                }
                
                if distance < 60.0 {  
                    Some((idx, distance))
                } else {
                    None
                }
            })
            .collect();

        let has_close_planet = planets_to_render.iter().any(|(_, dist)| *dist < 15.0);
        if has_close_planet {
            planets_to_render.retain(|(_, dist)| *dist < 15.0);
        }

        planets_to_render.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap());

        for (idx, distance) in planets_to_render {
            let body = &bodies[idx];
            
            let lod_skip = if distance < 8.0 {
                4  
            } else if distance < 15.0 {
                3  
            } else if distance < 30.0 {
                2  
            } else {
                1  
            };
            
            let model_matrix = create_model_matrix(
                body.position,
                body.scale,
                body.rotation
            );

            let uniforms = Uniforms {
                model_matrix,
                view_matrix,
                projection_matrix,
                viewport_matrix,
                time,
            };

            render(&mut framebuffer, &uniforms, &vertex_arrays, body.shader, lod_skip);
        }

        window
            .update_with_buffer(framebuffer.get_buffer(), WIDTH, HEIGHT)
            .unwrap();
    }
}
use nalgebra_glm::Vec3;
use crate::framebuffer::Framebuffer;
use crate::vertex::Vertex;
use crate::vertex::Uniforms;
use crate::shaders::*;
use crate::rings::ring_shader;

#[derive(Clone, Copy, Debug)]
pub enum FragmentShader {
    Sun,
    RockyPlanet,
    GasGiant,
    IcePlanet,
    LavaPlanet,
    CloudPlanet,
    Moon,
    Spaceship,
}

pub struct Fragment {
    pub vertex_position: Vec3,
    pub normal: Vec3,
    pub depth: f32,
}

pub fn fragment_shader(
    framebuffer: &mut Framebuffer,
    triangle: &[Vertex; 3],
    uniforms: &Uniforms,
    shader_type: FragmentShader,
) {
    let v0 = &triangle[0].position;
    let v1 = &triangle[1].position;
    let v2 = &triangle[2].position;

    let min_x = v0.x.min(v1.x).min(v2.x).floor() as i32;
    let max_x = v0.x.max(v1.x).max(v2.x).ceil() as i32;
    let min_y = v0.y.min(v1.y).min(v2.y).floor() as i32;
    let max_y = v0.y.max(v1.y).max(v2.y).ceil() as i32;

    let min_x = min_x.max(0);
    let max_x = max_x.min(framebuffer.width as i32 - 1);
    let min_y = min_y.max(0);
    let max_y = max_y.min(framebuffer.height as i32 - 1);

    let denominator = edge_function(v0, v1, v2);
    
    if denominator.abs() < 1e-6 {
        return;
    }

    let inv_denom = 1.0 / denominator;

    // Optimización: calcular diferencias una sola vez
    let v0_orig = triangle[0].original_position;
    let v1_orig = triangle[1].original_position;
    let v2_orig = triangle[2].original_position;
    
    let n0 = triangle[0].transformed_normal;
    let n1 = triangle[1].transformed_normal;
    let n2 = triangle[2].transformed_normal;

    for y in min_y..=max_y {
        for x in min_x..=max_x {
            let point = Vec3::new(x as f32 + 0.5, y as f32 + 0.5, 0.0);
            
            let w0 = edge_function(v1, v2, &point);
            let w1 = edge_function(v2, v0, &point);
            let w2 = edge_function(v0, v1, &point);

            if w0 >= 0.0 && w1 >= 0.0 && w2 >= 0.0 {
                let w0 = w0 * inv_denom;
                let w1 = w1 * inv_denom;
                let w2 = w2 * inv_denom;

                let depth = v0.z * w0 + v1.z * w1 + v2.z * w2;

                // Early depth test
                let index = y as usize * framebuffer.width + x as usize;
                if depth >= framebuffer.get_depth(index) {
                    continue;
                }

                let normal = (n0 * w0 + n1 * w1 + n2 * w2).normalize();
                let vertex_position = v0_orig * w0 + v1_orig * w1 + v2_orig * w2;

                let fragment = Fragment {
                    vertex_position,
                    normal,
                    depth,
                };

                let color = match shader_type {
                    FragmentShader::Sun => sun_shader(&fragment, uniforms.time),
                    FragmentShader::RockyPlanet => rocky_planet_shader(&fragment, uniforms.time),
                    FragmentShader::GasGiant => gas_giant_shader(&fragment, uniforms.time),
                    FragmentShader::IcePlanet => ice_planet_shader(&fragment, uniforms.time),
                    FragmentShader::LavaPlanet => lava_planet_shader(&fragment, uniforms.time),
                    FragmentShader::CloudPlanet => cloud_planet_shader(&fragment, uniforms.time),
                    FragmentShader::Moon => moon_shader(&fragment, uniforms.time),
                    FragmentShader::Spaceship => spaceship_shader(&fragment, uniforms.time),  
                };

                let color_u32 = Framebuffer::rgb_to_u32(color.x, color.y, color.z);
                framebuffer.set_pixel_unchecked(index, color_u32, depth);
            }
        }
    }
}

pub fn fragment_shader_rings(
    framebuffer: &mut Framebuffer,
    triangle: &[Vertex; 3],
    uniforms: &Uniforms,
) {
    let v0 = &triangle[0].position;
    let v1 = &triangle[1].position;
    let v2 = &triangle[2].position;

    let min_x = v0.x.min(v1.x).min(v2.x).floor() as i32;
    let max_x = v0.x.max(v1.x).max(v2.x).ceil() as i32;
    let min_y = v0.y.min(v1.y).min(v2.y).floor() as i32;
    let max_y = v0.y.max(v1.y).max(v2.y).ceil() as i32;

    let min_x = min_x.max(0);
    let max_x = max_x.min(framebuffer.width as i32 - 1);
    let min_y = min_y.max(0);
    let max_y = max_y.min(framebuffer.height as i32 - 1);

    let denominator = edge_function(v0, v1, v2);
    
    if denominator.abs() < 1e-6 {
        return;
    }

    let inv_denom = 1.0 / denominator;

    for y in min_y..=max_y {
        for x in min_x..=max_x {
            let point = Vec3::new(x as f32 + 0.5, y as f32 + 0.5, 0.0);
            
            let w0 = edge_function(v1, v2, &point);
            let w1 = edge_function(v2, v0, &point);
            let w2 = edge_function(v0, v1, &point);

            if w0 >= 0.0 && w1 >= 0.0 && w2 >= 0.0 {
                let w0 = w0 * inv_denom;
                let w1 = w1 * inv_denom;
                let w2 = w2 * inv_denom;

                let depth = v0.z * w0 + v1.z * w1 + v2.z * w2;

                let normal = (triangle[0].transformed_normal * w0 +
                             triangle[1].transformed_normal * w1 +
                             triangle[2].transformed_normal * w2).normalize();

                let vertex_position = triangle[0].original_position * w0 +
                                     triangle[1].original_position * w1 +
                                     triangle[2].original_position * w2;

                let fragment = Fragment {
                    vertex_position,
                    normal,
                    depth,
                };

                if let Some(color) = ring_shader(&fragment, uniforms.time) {
                    let color_u32 = Framebuffer::rgb_to_u32(color.x, color.y, color.z);
                    let index = y as usize * framebuffer.width + x as usize;
                    framebuffer.set_pixel_unchecked(index, color_u32, depth);
                }
            }
        }
    }
}

#[inline]
fn edge_function(a: &Vec3, b: &Vec3, c: &Vec3) -> f32 {
    (c.x - a.x) * (b.y - a.y) - (c.y - a.y) * (b.x - a.x)
}
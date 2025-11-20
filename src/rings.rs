use nalgebra_glm::Vec3;
use crate::fragment::Fragment;
use crate::shaders::noise2d;

pub fn ring_shader(fragment: &Fragment, time: f32) -> Option<Vec3> {
    let distance = (fragment.vertex_position.x.powi(2) + 
                   fragment.vertex_position.z.powi(2)).sqrt();
    
    let inner_radius = 1.2;
    let outer_radius = 2.0;
    
    if distance < inner_radius || distance > outer_radius {
        return None;
    }
    
    let height_threshold = 0.05;
    if fragment.vertex_position.y.abs() > height_threshold {
        return None;
    }
    
    let band_position = (distance - inner_radius) / (outer_radius - inner_radius);
    let bands = ((band_position * 20.0).sin() * 0.5 + 0.5);
    
    let color1 = Vec3::new(0.9, 0.85, 0.7);  
    let color2 = Vec3::new(0.7, 0.6, 0.5);  
    let color3 = Vec3::new(0.5, 0.45, 0.4);  
    
    let base_color = if bands > 0.66 {
        color1
    } else if bands > 0.33 {
        color2
    } else {
        color3
    };
    
    let gap_noise = noise2d(distance * 10.0, fragment.vertex_position.y * 50.0);
    let has_gap = (distance > 1.6 && distance < 1.65) || gap_noise < 0.2;
    
    if has_gap {
        return None; 
    }
    
    let particle_noise = noise2d(
        fragment.vertex_position.x * 100.0 + time * 0.1,
        fragment.vertex_position.z * 100.0
    );
    
    let particles = particle_noise * 0.3;
    
    let alpha = (1.0 - (distance - inner_radius) / (outer_radius - inner_radius)) * 0.7;
    
    let shimmer = ((fragment.vertex_position.x * 30.0 + time * 2.0).sin() * 0.5 + 0.5) * 0.1;
    
    let mut final_color = base_color * (1.0 + particles + shimmer);
    final_color = final_color * alpha;
    
    Some(final_color)
}

pub fn create_ring_mesh() -> Vec<(Vec3, Vec3)> {
    let mut vertices = Vec::new();
    let segments = 100;
    let inner_radius = 1.2;
    let outer_radius = 2.0;
    
    use std::f32::consts::PI;
    
    for i in 0..segments {
        let angle1 = (i as f32 / segments as f32) * 2.0 * PI;
        let angle2 = ((i + 1) as f32 / segments as f32) * 2.0 * PI;
        
        vertices.push((
            Vec3::new(inner_radius * angle1.cos(), 0.0, inner_radius * angle1.sin()),
            Vec3::new(0.0, 1.0, 0.0)
        ));
        vertices.push((
            Vec3::new(outer_radius * angle1.cos(), 0.0, outer_radius * angle1.sin()),
            Vec3::new(0.0, 1.0, 0.0)
        ));
        vertices.push((
            Vec3::new(outer_radius * angle2.cos(), 0.0, outer_radius * angle2.sin()),
            Vec3::new(0.0, 1.0, 0.0)
        ));
        
        vertices.push((
            Vec3::new(inner_radius * angle1.cos(), 0.0, inner_radius * angle1.sin()),
            Vec3::new(0.0, 1.0, 0.0)
        ));
        vertices.push((
            Vec3::new(outer_radius * angle2.cos(), 0.0, outer_radius * angle2.sin()),
            Vec3::new(0.0, 1.0, 0.0)
        ));
        vertices.push((
            Vec3::new(inner_radius * angle2.cos(), 0.0, inner_radius * angle2.sin()),
            Vec3::new(0.0, 1.0, 0.0)
        ));
    }
    
    vertices
}
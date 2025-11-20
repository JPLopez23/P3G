use nalgebra_glm::{Vec3, Vec4, Mat4};

#[derive(Clone)]
pub struct Vertex {
    pub position: Vec3,
    pub normal: Vec3,
    pub transformed_normal: Vec3,
    pub original_position: Vec3,
}

pub struct Uniforms {
    pub model_matrix: Mat4,
    pub view_matrix: Mat4,
    pub projection_matrix: Mat4,
    pub viewport_matrix: Mat4,
    pub time: f32,
}

pub fn vertex_shader(vertex: &Vertex, uniforms: &Uniforms) -> Vertex {
    let position = Vec4::new(
        vertex.position.x,
        vertex.position.y,
        vertex.position.z,
        1.0
    );

    let model_pos = uniforms.model_matrix * position;
    let view_pos = uniforms.view_matrix * model_pos;
    let proj_pos = uniforms.projection_matrix * view_pos;

    let w = proj_pos.w;
    let ndc_position = Vec4::new(
        proj_pos.x / w,
        proj_pos.y / w,
        proj_pos.z / w,
        1.0
    );

    let screen_position = uniforms.viewport_matrix * ndc_position;

    let normal_vec4 = Vec4::new(
        vertex.normal.x,
        vertex.normal.y,
        vertex.normal.z,
        0.0
    );
    
    let transformed_normal = uniforms.model_matrix * normal_vec4;
    let transformed_normal = Vec3::new(
        transformed_normal.x,
        transformed_normal.y,
        transformed_normal.z
    ).normalize();

    Vertex {
        position: Vec3::new(
            screen_position.x,
            screen_position.y,
            screen_position.z
        ),
        normal: vertex.normal,
        transformed_normal,
        original_position: vertex.original_position,
    }
}
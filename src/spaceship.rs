use nalgebra_glm::Vec3;
use crate::obj::Obj;
use crate::vertex::Vertex;
use std::f32::consts::PI;

pub struct Spaceship {
    pub position: Vec3,
    pub rotation: Vec3,
    pub scale: f32,
    vertex_array: Vec<Vertex>,
}

impl Spaceship {
    pub fn new(model_path: &str) -> Result<Self, std::io::Error> {
        let obj = Obj::load(model_path)?;
        let vertex_array = obj.get_vertex_array();
        
        println!("Nave cargada: {} vértices", vertex_array.len());
        
        Ok(Spaceship {
            position: Vec3::new(0.0, 0.0, 0.0),
            rotation: Vec3::new(0.0, 0.0, 0.0),
            scale: 0.15,
            vertex_array,
        })
    }
    
    pub fn follow_camera(&mut self, camera_eye: Vec3, camera_center: Vec3) {
        let forward = (camera_center - camera_eye).normalize();
        
        let offset_forward = 2.0;
        let offset_right = 1.2;
        let offset_down = -0.8;
        
        let up = Vec3::new(0.0, 1.0, 0.0);
        let right = forward.cross(&up).normalize();
        
        self.position = camera_eye 
            + forward * offset_forward
            + right * offset_right
            + Vec3::new(0.0, offset_down, 0.0);
        
        let base_rotation = PI * 1.5; 
        self.rotation.y = forward.z.atan2(forward.x) + base_rotation;
        self.rotation.x = forward.y * 0.2;
    }
    
    pub fn get_vertices(&self) -> &[Vertex] {
        &self.vertex_array
    }
}
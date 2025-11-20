use nalgebra_glm::Vec3;
use crate::vertex::Vertex;
use std::fs::File;
use std::io::{BufRead, BufReader};

pub struct Obj {
    vertices: Vec<Vec3>,
    normals: Vec<Vec3>,
    faces: Vec<Face>,
}

struct Face {
    vertex_indices: [usize; 3],
    normal_indices: [usize; 3],
}

impl Obj {
    pub fn load(filename: &str) -> Result<Self, std::io::Error> {
        let file = File::open(filename)?;
        let reader = BufReader::new(file);

        let mut vertices = Vec::new();
        let mut normals = Vec::new();
        let mut faces = Vec::new();

        for line in reader.lines() {
            let line = line?;
            let parts: Vec<&str> = line.split_whitespace().collect();

            if parts.is_empty() {
                continue;
            }

            match parts[0] {
                "v" => {
                    if parts.len() >= 4 {
                        let x: f32 = parts[1].parse().unwrap_or(0.0);
                        let y: f32 = parts[2].parse().unwrap_or(0.0);
                        let z: f32 = parts[3].parse().unwrap_or(0.0);
                        vertices.push(Vec3::new(x, y, z));
                    }
                }
                "vn" => {
                    if parts.len() >= 4 {
                        let x: f32 = parts[1].parse().unwrap_or(0.0);
                        let y: f32 = parts[2].parse().unwrap_or(0.0);
                        let z: f32 = parts[3].parse().unwrap_or(0.0);
                        normals.push(Vec3::new(x, y, z));
                    }
                }
                "f" => {
                    if parts.len() >= 4 {
                        let mut vertex_indices = [0usize; 3];
                        let mut normal_indices = [0usize; 3];

                        for i in 0..3 {
                            let face_part: Vec<&str> = parts[i + 1].split('/').collect();
                            vertex_indices[i] = face_part[0].parse::<usize>().unwrap_or(1) - 1;
                            
                            if face_part.len() > 2 && !face_part[2].is_empty() {
                                normal_indices[i] = face_part[2].parse::<usize>().unwrap_or(1) - 1;
                            } else {
                                normal_indices[i] = vertex_indices[i];
                            }
                        }

                        faces.push(Face {
                            vertex_indices,
                            normal_indices,
                        });
                    }
                }
                _ => {}
            }
        }

        Ok(Obj {
            vertices,
            normals,
            faces,
        })
    }

    pub fn get_vertex_array(&self) -> Vec<Vertex> {
        let mut vertex_array = Vec::new();

        for face in &self.faces {
            for i in 0..3 {
                let position = self.vertices[face.vertex_indices[i]];
                let normal = if face.normal_indices[i] < self.normals.len() {
                    self.normals[face.normal_indices[i]]
                } else {
                    Vec3::new(0.0, 1.0, 0.0)
                };

                vertex_array.push(Vertex {
                    position,
                    normal,
                    transformed_normal: normal,
                    original_position: position,
                });
            }
        }

        vertex_array
    }
}
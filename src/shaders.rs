use nalgebra_glm::Vec3;
use crate::fragment::Fragment;

pub fn noise2d(x: f32, y: f32) -> f32 {
    let x = x.abs();
    let y = y.abs();
    let n = (x * 12.9898 + y * 78.233).sin() * 43758.5453;
    n.fract()
}

pub fn fbm(mut x: f32, mut y: f32, octaves: i32) -> f32 {
    let mut value = 0.0;
    let mut amplitude = 0.5;
    let mut frequency = 1.0;
    
    for _ in 0..octaves {
        value += amplitude * noise2d(x * frequency, y * frequency);
        frequency *= 2.0;
        amplitude *= 0.5;
        x += 100.0;
        y += 100.0;
    }
    
    value
}

pub fn sun_shader(fragment: &Fragment, time: f32) -> Vec3 {
    let base_color = Vec3::new(1.0, 0.9, 0.3);
    
    let spot_noise = fbm(
        fragment.vertex_position.x * 3.0 + time * 0.2,
        fragment.vertex_position.y * 3.0,
        4
    );
    let dark_spots = if spot_noise < 0.3 {
        Vec3::new(0.8, 0.5, 0.1)
    } else {
        base_color
    };
    
    let edge_glow = 1.0 - fragment.normal.z.abs();
    let prominence = (edge_glow * 3.0).clamp(0.0, 1.0);
    let prominence_color = Vec3::new(1.0, 0.6, 0.0) * prominence;
    
    let pulse = ((time * 2.0).sin() * 0.5 + 0.5) * 0.3;
    let glow = Vec3::new(1.0, 0.8, 0.4) * pulse;
    
    let granulation = noise2d(
        fragment.vertex_position.x * 8.0,
        fragment.vertex_position.y * 8.0
    ) * 0.15;
    
    let mut final_color = dark_spots + prominence_color + glow;
    final_color = final_color * (1.0 + granulation);
    
    final_color * 1.5
}

pub fn rocky_planet_shader(fragment: &Fragment, time: f32) -> Vec3 {
    let _base_color = Vec3::new(0.6, 0.5, 0.4);
    
    let continent_noise = fbm(
        fragment.vertex_position.x * 2.0,
        fragment.vertex_position.y * 2.0,
        5
    );
    
    let terrain_color = if continent_noise > 0.5 {
        Vec3::new(0.5, 0.4, 0.3)
    } else {
        Vec3::new(0.2, 0.3, 0.5)
    };
    
    let mountain_noise = fbm(
        fragment.vertex_position.x * 5.0,
        fragment.vertex_position.y * 5.0,
        3
    );
    
    let mountains = if mountain_noise > 0.65 && continent_noise > 0.5 {
        Vec3::new(0.7, 0.7, 0.7) 
    } else {
        terrain_color
    };
    
    let vegetation = fbm(
        fragment.vertex_position.x * 3.0 + 50.0,
        fragment.vertex_position.y * 3.0 + 50.0,
        4
    );
    
    let detail_color = if continent_noise > 0.5 {
        if vegetation > 0.6 {
            Vec3::new(0.3, 0.5, 0.3) 
        } else if vegetation < 0.35 {
            Vec3::new(0.8, 0.7, 0.5) 
        } else {
            mountains
        }
    } else {
        mountains
    };
    
    let cloud_noise = fbm(
        fragment.vertex_position.x * 4.0 + time * 0.3,
        fragment.vertex_position.y * 4.0,
        3
    );
    
    let clouds = if cloud_noise > 0.7 {
        Vec3::new(1.0, 1.0, 1.0) * 0.5
    } else {
        Vec3::new(0.0, 0.0, 0.0)
    };
    
    let atmosphere = (1.0 - fragment.normal.z.abs()).powf(3.0);
    let atmo_color = Vec3::new(0.5, 0.7, 1.0) * atmosphere * 0.3;
    
    detail_color + clouds + atmo_color
}

pub fn gas_giant_shader(fragment: &Fragment, time: f32) -> Vec3 {
    let band_position = fragment.vertex_position.y * 5.0;
    let band = band_position.sin() * 0.5 + 0.5;
    
    let band_color1 = Vec3::new(0.9, 0.7, 0.5);
    let band_color2 = Vec3::new(0.7, 0.5, 0.3); 
    let band_color3 = Vec3::new(0.95, 0.85, 0.7); 
    
    let base_bands = if band > 0.66 {
        band_color1
    } else if band > 0.33 {
        band_color2
    } else {
        band_color3
    };
    
    let turbulence = fbm(
        fragment.vertex_position.x * 4.0 + time * 0.1,
        fragment.vertex_position.y * 6.0,
        5
    );
    
    let turb_offset = (turbulence - 0.5) * 0.3;
    
    let storm_center_x = (time * 0.2).sin() * 0.3;
    let storm_center_y = 0.2;
    
    let dist_to_storm = ((fragment.vertex_position.x - storm_center_x).powi(2) + 
                         (fragment.vertex_position.y - storm_center_y).powi(2)).sqrt();
    
    let storm_color = if dist_to_storm < 0.3 {
        let storm_intensity = (1.0 - dist_to_storm / 0.3).powf(2.0);
        Vec3::new(0.8, 0.3, 0.2) * storm_intensity
    } else {
        Vec3::new(0.0, 0.0, 0.0)
    };
    
    let color_variation = noise2d(
        fragment.vertex_position.x * 10.0,
        fragment.vertex_position.y * 10.0
    ) * 0.1;
    
    let small_storms = fbm(
        fragment.vertex_position.x * 8.0 + time * 0.15,
        fragment.vertex_position.y * 8.0,
        3
    );
    
    let small_storm_color = if small_storms > 0.75 {
        Vec3::new(0.9, 0.8, 0.7) * 0.3
    } else {
        Vec3::new(0.0, 0.0, 0.0)
    };
    
    let mut final_color = base_bands * (1.0 + turb_offset + color_variation);
    final_color = final_color + storm_color + small_storm_color;
    
    let edge = (1.0 - fragment.normal.z.abs()).powf(2.0);
    final_color * (1.0 + edge * 0.2)
}

pub fn ice_planet_shader(fragment: &Fragment, time: f32) -> Vec3 {
    let base_color = Vec3::new(0.8, 0.9, 1.0);
    
    let ice_cracks = fbm(
        fragment.vertex_position.x * 6.0,
        fragment.vertex_position.y * 6.0,
        4
    );
    
    let crack_color = if ice_cracks > 0.7 {
        Vec3::new(0.5, 0.6, 0.8)
    } else {
        base_color
    };
    
    let frost = noise2d(
        fragment.vertex_position.x * 15.0,
        fragment.vertex_position.y * 15.0
    ) * 0.2;
    
    let shimmer = ((fragment.vertex_position.x * 20.0 + time * 2.0).sin() * 0.5 + 0.5) * 0.1;
    
    crack_color * (1.0 + frost + shimmer)
}

pub fn lava_planet_shader(fragment: &Fragment, time: f32) -> Vec3 {
    let lava_flow = fbm(
        fragment.vertex_position.x * 3.0,
        fragment.vertex_position.y * 3.0 + time * 0.5,
        5
    );
    
    let hot_color = Vec3::new(1.0, 0.3, 0.0);
    let cool_color = Vec3::new(0.3, 0.1, 0.0);
    
    let lava_color = if lava_flow > 0.5 {
        hot_color
    } else {
        cool_color
    };
    
    let cracks = fbm(
        fragment.vertex_position.x * 8.0,
        fragment.vertex_position.y * 8.0,
        3
    );
    
    let crack_glow = if cracks > 0.65 {
        Vec3::new(1.0, 0.8, 0.0) * 0.5
    } else {
        Vec3::new(0.0, 0.0, 0.0)
    };
    
    let pulse = ((time * 3.0).sin() * 0.5 + 0.5) * 0.2;
    
    (lava_color + crack_glow) * (1.0 + pulse)
}

pub fn cloud_planet_shader(fragment: &Fragment, time: f32) -> Vec3 {
    let cloud_layer1 = fbm(
        fragment.vertex_position.x * 3.0 + time * 0.2,
        fragment.vertex_position.y * 3.0,
        5
    );
    
    let cloud_layer2 = fbm(
        fragment.vertex_position.x * 5.0 - time * 0.15,
        fragment.vertex_position.y * 5.0,
        4
    );
    
    let base_atmosphere = Vec3::new(0.6, 0.7, 0.9);
    let bright_clouds = Vec3::new(0.95, 0.95, 1.0);
    
    let cloud_mix = (cloud_layer1 + cloud_layer2) / 2.0;
    
    let color = base_atmosphere * (1.0 - cloud_mix) + bright_clouds * cloud_mix;
    
    color
}

pub fn moon_shader(fragment: &Fragment, _time: f32) -> Vec3 {
    let base_color = Vec3::new(0.7, 0.7, 0.7);
    
    let craters = fbm(
        fragment.vertex_position.x * 5.0,
        fragment.vertex_position.y * 5.0,
        4
    );
    
    let crater_color = if craters > 0.7 {
        Vec3::new(0.4, 0.4, 0.4)
    } else {
        base_color
    };
    
    let detail = noise2d(
        fragment.vertex_position.x * 20.0,
        fragment.vertex_position.y * 20.0
    ) * 0.15;
    
    crater_color * (1.0 + detail)
}

pub fn spaceship_shader(fragment: &Fragment, _time: f32) -> Vec3 {
    let world_pos = fragment.vertex_position;
    
    let light_dir = Vec3::new(0.5, -0.3, 1.0).normalize();
    let light_intensity = fragment.normal.dot(&light_dir).max(0.0);
    
    let base_color = if world_pos.z < -0.5 {
        if world_pos.z < -0.7 {
            Vec3::new(1.0, 0.7, 0.0)
        } else {
            Vec3::new(0.56, 0.17, 0.05)
        }
    } else if world_pos.z > 0.75 {
        if world_pos.z > 1.0 {
            Vec3::new(0.56, 0.17, 0.05)
        } else {
            Vec3::new(0.9, 0.86, 0.86)
        }
    } else if world_pos.z > 0.4 && world_pos.z <= 0.75 {
        let lateral_dist = world_pos.x.abs();
        if lateral_dist < 0.4 {
            Vec3::new(0.94, 0.94, 0.94)
        } else {
            Vec3::new(0.31, 0.47, 0.48)
        }
    } else {
        Vec3::new(0.31, 0.47, 0.48)
    };
    
    let ambient = 0.3;
    let diffuse = 0.7 * light_intensity;
    let final_intensity = (ambient + diffuse).clamp(0.0, 1.0);
    
    base_color * final_intensity
}
pub struct ThreeDModel {
    pub meshes: Vec<ThreeDModelMesh>,
    pub materials: Vec<ThreeDModelMaterial>,
}

pub struct ThreeDModelMesh {
    pub name: String,
    pub vertices: Vec<ThreeDModelVertex>,
    pub indices: Vec<u32>,
    pub material_index: u32,
}

pub struct ThreeDModelVertex {
    pub position: [f32; 3],
    pub tex_coords: [f32; 2],
    pub normal: [f32; 3],
}

pub struct ThreeDModelMaterial {
    pub name: String,
    pub diffuse: Vec<u8>,
}

pub struct ThreeDModelInstance {
    pub position: cgmath::Vector3<f32>,
    pub rotation: cgmath::Quaternion<f32>,
}
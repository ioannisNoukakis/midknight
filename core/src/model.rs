pub struct Actor {
    pub id: String,
    pub instances: Vec<ActorInstance>,
}

impl Actor {
    pub fn new(id: &str, instances: Vec<ActorInstance>) -> Self {
        Self {
            id: id.to_string(),
            instances,
        }
    }

    pub fn update_instances(&mut self, instances: Vec<ActorInstance>) {
        self.instances = instances;
    }
}

pub struct ActorInstance {
    pub position: cgmath::Vector3<f32>,
    pub rotation: cgmath::Quaternion<f32>,
}

impl ActorInstance {
    pub fn to_model_instance(&self) -> ThreeDModelInstance {
        ThreeDModelInstance {
            position: self.position,
            rotation: self.rotation,
        }
    }
}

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
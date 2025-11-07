use cgmath::{EuclideanSpace, InnerSpace};

#[rustfmt::skip]
pub const OPENGL_TO_WGPU_MATRIX: cgmath::Matrix4<f32> = cgmath::Matrix4::from_cols(
    cgmath::Vector4::new(1.0, 0.0, 0.0, 0.0),
    cgmath::Vector4::new(0.0, 1.0, 0.0, 0.0),
    cgmath::Vector4::new(0.0, 0.0, 0.5, 0.0),
    cgmath::Vector4::new(0.0, 0.0, 0.5, 1.0),
);

pub struct Camera {
    pub position: cgmath::Point3<f32>,
    pub orientation: cgmath::Quaternion<f32>,
    pub aspect: f32,
    pub fovy: f32,
    pub znear: f32,
    pub zfar: f32,
}

impl Camera {

    fn forward(&self) -> cgmath::Vector3<f32> {
        // Rotate the default forward direction (-Z axis)
        let forward_quat = cgmath::Quaternion::new(0.0, 0.0, 0.0, -1.0);
        let rotated = self.orientation * forward_quat * self.orientation.conjugate();
        cgmath::Vector3::new(rotated.v.x, rotated.v.y, rotated.v.z).normalize()
    }

    fn right(&self) -> cgmath::Vector3<f32> {
        let right_quat = cgmath::Quaternion::new(0.0, 1.0, 0.0, 0.0);
        let rotated = self.orientation * right_quat * self.orientation.conjugate();
        cgmath::Vector3::new(rotated.v.x, rotated.v.y, rotated.v.z).normalize()
    }

    fn up(&self) -> cgmath::Vector3<f32> {
        let up_quat = cgmath::Quaternion::new(0.0, 0.0, 1.0, 0.0);
        let rotated = self.orientation * up_quat * self.orientation.conjugate();
        cgmath::Vector3::new(rotated.v.x, rotated.v.y, rotated.v.z).normalize()
    }

    // FIXME Verify the mathematics here are correct
    pub fn set_target(&mut self, target: cgmath::Point3<f32>) {
        // Calculate the new forward vector
        let forward = (target - self.position).normalize();
        // Calculate the right vector
        let world_up = cgmath::Vector3::unit_y();
        let right = forward.cross(world_up).normalize();
        // Recalculate the up vector
        let up = right.cross(forward).normalize();
        // Create a rotation matrix from the new basis vectors
        let rotation_matrix = cgmath::Matrix3::from_cols(right, up, -forward);
        // Convert the rotation matrix to a quaternion
        self.orientation = cgmath::Quaternion::from(rotation_matrix);
    }

    pub fn rotate_on_self(&mut self, axis: cgmath::Vector3<f32>, angle_radians: f32) {
        let half_angle = angle_radians * 0.5;
        let axis_norm = axis.normalize();
        let rotation = cgmath::Quaternion::new(
            half_angle.cos(),
            half_angle.sin() * axis_norm.x,
            half_angle.sin() * axis_norm.y,
            half_angle.sin() * axis_norm.z,
        );
        // Note here that we always multiply the new local rotation on the left side of the existing orientation.
        // Otherwise, we would be rotating in world space instead of local space.
        self.orientation = (rotation * self.orientation).normalize();
    }

    /// Rotate the camera around a target point by a given angle (in radians) around a specified axis.
    /// # Arguments
    /// * `target` - The point to rotate around.
    /// * `axis` - The axis to rotate around (should be a normalized vector).
    /// * `angle_radians` - The angle to rotate by, in radians.
    /// # Mathematics involved
    /// This method uses quaternion rotation to achieve smooth and gimbal-lock-free rotation. Using
    /// the general form of quaternion rotation Q:
    /// Q = [cos(θ/2), sin(θ/2) * V] where V is the normalized axis at the origin and θ is the angle
    /// of rotation.
    /// The quaternion rotation formula Q * p * Q_conjugate rotates a point about the origin.
    /// To rotate around an arbitrary `target`, translate the point so `target` becomes the origin:
    /// `p_relative = p - target`. Apply the quaternion rotation to `p_relative`, then translate back:
    /// `p' = rotated_relative + target`. This translation is necessary because the general quaternion
    /// rotation is defined only for rotations about the origin.
    pub fn rotate_around(&mut self, target: cgmath::Point3<f32>, axis: cgmath::Vector3<f32>, angle_radians: f32) {
        let half_angle = angle_radians * 0.5;
        // Creating the general form of quaternion rotation Q for the given axis and angle
        let axis_norm = axis.normalize();
        let rotation = cgmath::Quaternion::new(
            half_angle.cos(),
            half_angle.sin() * axis_norm.x,
            half_angle.sin() * axis_norm.y,
            half_angle.sin() * axis_norm.z,
        );

        // Translate position to be relative to target, apply rotation, then translate back
        let relative_pos = self.position - target;
        let new_relative_position = (rotation
            * cgmath::Quaternion::new(0.0, relative_pos.x, relative_pos.y, relative_pos.z)
            * rotation.conjugate()).v;
        let new_position = new_relative_position + target.to_vec();
        self.position = cgmath::Point3::new(new_position.x, new_position.y, new_position.z);

        // Also rotate the orientation of the camera by the same rotation to have it face the correct direction
        // Note here that we always multiply the new local rotation on the left side of the existing orientation.
        // Otherwise, we would be rotating in world space instead of local space.
        self.orientation = (rotation * self.orientation).normalize();
    }

    fn build_view_projection_matrix(&self) -> cgmath::Matrix4<f32> {
        let target = self.position + self.forward();
        let view = cgmath::Matrix4::look_at_rh(self.position, target, self.up());
        let proj = cgmath::perspective(cgmath::Deg(self.fovy), self.aspect, self.znear, self.zfar);
        OPENGL_TO_WGPU_MATRIX * proj * view
    }
}

#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct CameraUniform {
    // We can't use cgmath with bytemuck directly, so we'll have
    // to convert the Matrix4 into a 4x4 f32 array
    view_proj: [[f32; 4]; 4],
}

impl CameraUniform {
    pub fn new() -> Self {
        use cgmath::SquareMatrix;
        Self {
            view_proj: cgmath::Matrix4::identity().into(),
        }
    }

    pub fn update_view_proj(&mut self, camera: &Camera) {
        self.view_proj = camera.build_view_projection_matrix().into();
    }
}

unsafe impl bytemuck::Pod for CameraUniform {}
unsafe impl bytemuck::Zeroable for CameraUniform {}
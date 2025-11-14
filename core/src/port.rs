pub trait MidKnightAssetPort {
    fn load_asset_raw_bytes(&self, path: &str) -> anyhow::Result<Vec<u8>>;
    
    fn load_obj(&self, path: &str) -> anyhow::Result<crate::model::ThreeDModel>;
}

pub trait MidKnightRendererPort {
    fn add_actor_to_scene(
        &mut self,
        actor: &crate::model::Actor,
        models: crate::model::ThreeDModel
    ) -> anyhow::Result<()>;
    
    fn remove_actor_from_scene(&mut self, actor_id: &str) -> anyhow::Result<()>;

    fn update_actor(&mut self, actor: &crate::model::Actor) -> anyhow::Result<()>;

    fn update_camera(&mut self, camera: &crate::model::Camera) -> anyhow::Result<()>;

    fn render(&mut self) -> anyhow::Result<()>;

    fn on_resize(
        &mut self,
        camera: &crate::model::Camera,
        width: u32,
        height: u32,
    ) -> anyhow::Result<()>;
}
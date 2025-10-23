pub trait MidKnightAssetPort {
    fn load_asset_raw_bytes(&self, path: &str) -> anyhow::Result<Vec<u8>>;
}
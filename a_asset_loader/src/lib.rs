use core::port::MidKnightAssetPort;

pub struct GeneralPurposeAssetLoader;

impl MidKnightAssetPort for GeneralPurposeAssetLoader {
    fn load_asset_raw_bytes(&self, path: &str) -> anyhow::Result<Vec<u8>> {
        let data = std::fs::read(path)?;
        Ok(data)
    }
}
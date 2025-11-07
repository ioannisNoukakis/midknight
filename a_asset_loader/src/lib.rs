use std::io::{BufReader, Cursor};
use core::port::MidKnightAssetPort;

pub struct GeneralPurposeAssetLoader;

impl MidKnightAssetPort for GeneralPurposeAssetLoader {
    fn load_asset_raw_bytes(&self, path: &str) -> anyhow::Result<Vec<u8>> {
        let data = std::fs::read(path)?;
        Ok(data)
    }

    fn load_obj(&self, path: &str) -> anyhow::Result<core::model::ThreeDModel> {
        let model_directory = std::path::Path::new(path)
            .parent()
            .ok_or_else(|| anyhow::anyhow!("Failed to get parent directory of the OBJ file"))?;
        let obj_text = std::fs::read_to_string(path)?;
        let obj_cursor = Cursor::new(obj_text);
        let mut obj_reader = BufReader::new(obj_cursor);

        let (models, obj_materials) = tobj::load_obj_buf(
            &mut obj_reader,
            &tobj::LoadOptions {
                triangulate: true,
                single_index: true,
                ..Default::default()
            },
            |p| {
                let mat_text = std::fs::read_to_string(model_directory.join(p)).unwrap();
                tobj::load_mtl_buf(&mut BufReader::new(Cursor::new(mat_text)))
            },
        )?;

        let meshes = models
            .into_iter()
            .map(|m| {
                let vertices = (0..m.mesh.positions.len() / 3)
                    .map(|i| core::model::ThreeDModelVertex {
                        position: [
                            m.mesh.positions[i * 3],
                            m.mesh.positions[i * 3 + 1],
                            m.mesh.positions[i * 3 + 2],
                        ],
                        tex_coords: [m.mesh.texcoords[i * 2], 1.0 - m.mesh.texcoords[i * 2 + 1]],
                        normal: if m.mesh.normals.is_empty() {
                            [0.0, 0.0, 0.0]
                        } else {
                            [
                                m.mesh.normals[i * 3],
                                m.mesh.normals[i * 3 + 1],
                                m.mesh.normals[i * 3 + 2],
                            ]
                        },
                    })
                    .collect::<Vec<_>>();
                core::model::ThreeDModelMesh {
                    name: m.name,
                    vertices,
                    indices: m.mesh.indices,
                    material_index: m.mesh.material_id.unwrap_or(0) as u32,
                }
            })
            .collect::<Vec<_>>();

        let mut materials = Vec::new();
        for mat in obj_materials.unwrap_or_default() {
            if let Some(diffuse_texture_path) = mat.diffuse_texture {
                materials.push(core::model::ThreeDModelMaterial {
                    name: mat.name,
                    // get the parent directory of the obj file then join with the diffuse texture path and read
                    diffuse: std::fs::read(model_directory.join(&diffuse_texture_path))?
                });
            }
        }

        Ok(core::model::ThreeDModel { meshes, materials })
    }
}

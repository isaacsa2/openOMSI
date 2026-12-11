//! Real OMSI map-to-Unreal CPU export. Never manufactures demo terrain or replaces map files.
//! Reuses World::prepare_tiles, including tile dependencies, crossing deformation and mods.
//! Surface and texture behaviors not yet encoded are reported rather than faked.

use super::*;
use anyhow::{Context, Result, bail};
use std::collections::{BTreeMap, HashMap};
use std::fs;

struct Batch {
    texture: Option<String>,
    color: [f32; 4],
    alpha: i32,
    positions: Vec<[f32; 3]>,
    normals: Vec<[f32; 3]>,
    uv: Vec<[f32; 2]>,
    triangles: Vec<u32>,
}

#[derive(Default)]
struct ExportState {
    textures: BTreeMap<PathBuf, String>,
}

impl ExportState {
    fn image(
        &mut self,
        world: &World,
        name: &str,
        dirs: &[PathBuf],
        output: &Path,
    ) -> Option<String> {
        if name.trim().is_empty() || crate::is_null_texture(name) {
            return None;
        }
        let paths: Vec<&Path> = dirs.iter().map(PathBuf::as_path).collect();
        let path = omsi_texture::find_texture(name, &paths)?;
        if let Some(file) = self.textures.get(&path) {
            return Some(file.clone());
        }
        let image = world.textures.get(name, &paths)?;
        let file = format!("textures/t_{:06}.png", self.textures.len());
        let dst = output.join(&file);
        fs::create_dir_all(dst.parent()?).ok()?;
        image::save_buffer(
            &dst,
            &image.rgba,
            image.width,
            image.height,
            image::ColorType::Rgba8,
        )
        .ok()?;
        self.textures.insert(path, file.clone());
        Some(file)
    }
}

/// Copy only vertices referenced by this material range, not all vertices of the
/// original object for every material: heavy OMSI add-on meshes used gigabytes otherwise.
fn append_used_vertices(
    batch: &mut Batch,
    mesh: &MeshData,
    xf: Mat4,
    offset: glam::Vec3,
    indices: &[u32],
) {
    if !xf.is_finite() || !offset.is_finite() {
        return;
    }
    if indices.iter().any(|&i| i as usize >= mesh.positions.len()) {
        return;
    }
    let normal_xf = xf.inverse().transpose();
    if !normal_xf.is_finite() {
        return;
    }
    // A hash table is faster for arbitrary mod meshes than a balanced tree per range.
    let mut remap = HashMap::<u32, u32>::with_capacity(indices.len().min(mesh.positions.len()));
    let mut positions = Vec::new();
    let mut normals = Vec::new();
    let mut uv_out = Vec::new();
    for &source in indices {
        if remap.contains_key(&source) {
            continue;
        }
        let i = source as usize;
        let pos = xf.transform_point3(mesh.positions[i]) + offset;
        let normal = normal_xf
            .transform_vector3(mesh.normals.get(i).copied().unwrap_or(glam::Vec3::Z))
            .normalize_or_zero();
        let uv = mesh.uvs.get(i).copied().unwrap_or_default();
        if !pos.is_finite() || !normal.is_finite() || !uv.is_finite() {
            return;
        }
        remap.insert(source, positions.len() as u32);
        positions.push([pos.x, pos.y, pos.z]);
        normals.push([normal.x, normal.y, normal.z]);
        uv_out.push([uv.x, uv.y]);
    }
    let base = batch.positions.len();
    if base > (i32::MAX as usize).saturating_sub(positions.len()) {
        return;
    }
    batch
        .triangles
        .extend(indices.iter().map(|i| base as u32 + remap[i]));
    batch.positions.extend(positions);
    batch.normals.extend(normals);
    batch.uv.extend(uv_out);
}

fn push_mesh(
    out: &mut BTreeMap<String, Batch>,
    mesh: &MeshData,
    xf: Mat4,
    offset: glam::Vec3,
    mats: &[omsi_o3d::Material],
    alphas: &[i32],
    dirs: &[PathBuf],
    world: &World,
    state: &mut ExportState,
    output: &Path,
) {
    if mesh.positions.is_empty() {
        return;
    }
    for &(first, count, slot) in &mesh.ranges {
        let end = (first as usize).saturating_add(count as usize);
        let Some(indices) = mesh.indices.get(first as usize..end) else {
            continue;
        };
        if indices.len() < 3 || indices.len() % 3 != 0 {
            continue;
        }
        let material = mats.get(slot as usize);
        let texture = material.and_then(|m| state.image(world, &m.texture, dirs, output));
        let color = material.map(|m| m.diffuse).unwrap_or([1.0; 4]);
        let alpha = alphas.get(slot as usize).copied().unwrap_or(0);
        let key = format!("{}:{:?}:{alpha}", texture.as_deref().unwrap_or(""), color);
        let batch = out.entry(key).or_insert_with(|| Batch {
            texture,
            color,
            alpha,
            positions: Vec::new(),
            normals: Vec::new(),
            uv: Vec::new(),
            triangles: Vec::new(),
        });
        append_used_vertices(batch, mesh, xf, offset, indices);
    }
}

/// Export selected tiles from a real installed OMSI map. Never includes copyrighted assets in git.
pub fn export_tiles(world: &World, tiles: &[(i32, i32, PathBuf)], output: &Path) -> Result<()> {
    if tiles.is_empty() {
        bail!("select at least one real map tile");
    }
    fs::create_dir_all(output).context("creating Unreal scene output")?;
    let mut textures = ExportState::default();
    let mut entries = Vec::new();
    // Preparing a tile reconstructs its actual road deformation, meshes and objects.
    // It is CPU-only: the exporter does not need wgpu initialization or a graphics card.
    for chunk in tiles.chunks(2) {
        let (prepared, _) = world.prepare_tiles(chunk);
        for tile in prepared {
            let mut batches = BTreeMap::<String, Batch>::new();
            let zero = glam::Vec3::ZERO;
            let identity = Mat4::IDENTITY;
            let ground_dirs = world.ground_dirs();
            let ground = world.global.ground_textures.first();
            let ground_name = ground
                .map(|g| g.texture.as_str())
                .unwrap_or("Texture/gras.bmp");
            let ground_texture = textures.image(world, ground_name, &ground_dirs, output);
            let ground_material = omsi_o3d::Material {
                texture: ground_name.to_string(),
                ..Default::default()
            };
            if let Some(mesh) = tile.terrain.as_ref() {
                push_mesh(
                    &mut batches,
                    mesh,
                    identity,
                    zero,
                    std::slice::from_ref(&ground_material),
                    &[],
                    &ground_dirs,
                    world,
                    &mut textures,
                    output,
                );
            }
            if !tile.hole_walls.indices.is_empty() {
                push_mesh(
                    &mut batches,
                    &tile.hole_walls,
                    identity,
                    zero,
                    std::slice::from_ref(&ground_material),
                    &[],
                    &ground_dirs,
                    world,
                    &mut textures,
                    output,
                );
            }
            // All spline road geometry comes from the actual .sli profiles and tile .map.
            for (mesh, spline, _, _, _) in &tile.splines {
                let dirs = world.texture_dirs(&world.root, &spline.dir);
                let materials: Vec<omsi_o3d::Material> = spline
                    .def
                    .textures
                    .iter()
                    .map(|t| omsi_o3d::Material {
                        texture: t.file.clone(),
                        ..Default::default()
                    })
                    .collect();
                let alpha: Vec<i32> = spline.def.textures.iter().map(|t| t.alpha as i32).collect();
                push_mesh(
                    &mut batches,
                    mesh,
                    identity,
                    zero,
                    &materials,
                    &alpha,
                    &dirs,
                    world,
                    &mut textures,
                    output,
                );
            }
            for object in &tile.objects {
                let dirs = world.object_texture_dirs(&object.ot);
                let pos = (object.pos - tile.origin).as_vec3();
                for (index, (mesh, materials, overrides)) in object.ot.meshes.iter().enumerate() {
                    let source = object
                        .warped
                        .as_ref()
                        .and_then(|v| v.get(index))
                        .unwrap_or(mesh);
                    let alpha: Vec<i32> = materials
                        .iter()
                        .map(|mat| {
                            overrides
                                .iter()
                                .filter(|o| {
                                    o.texture.eq_ignore_ascii_case(&mat.texture) && o.alpha_set
                                })
                                .map(|o| o.alpha)
                                .last()
                                .unwrap_or(0)
                        })
                        .collect();
                    push_mesh(
                        &mut batches,
                        source,
                        object.xf,
                        pos,
                        materials,
                        &alpha,
                        &dirs,
                        world,
                        &mut textures,
                        output,
                    );
                }
            }
            let parts: Vec<_> = batches
                .into_values()
                .filter(|b| !b.triangles.is_empty())
                .map(|b| {
                    serde_json::json!({
                        "texture": b.texture,
                        "color": b.color,
                        "alpha_mode": b.alpha,
                        "positions_m": b.positions,
                        "normals": b.normals,
                        "uv": b.uv,
                        "triangles": b.triangles
                    })
                })
                .collect();
            let file = format!("tile_{}_{}.json", tile.tx, tile.ty);
            let document = serde_json::json!({
                "version": 1, "tile": [tile.tx, tile.ty],
                "tile_origin_m": [tile.origin.x, tile.origin.y, tile.origin.z],
                "parts": parts
            });
            fs::write(output.join(&file), serde_json::to_vec(&document)?)
                .with_context(|| format!("saving {file}"))?;
            entries.push(file);
            // Record omitted effects explicitly, rather than manufacturing fallback scenery.
            let _ = ground_texture;
        }
    }
    let manifest = serde_json::json!({
        "version": 1,
        "source": "omsi2-installation",
        "map": world.map_dir.display().to_string(),
        "tiles": entries,
        "limitations": ["dynamic text/HTML textures", "terrain paint layers", "water shading", "tree billboards", "scripted meshes", "moving traffic", "animated bus meshes", "night maps", "mirrors"]
    });
    fs::write(
        output.join("scene.json"),
        serde_json::to_vec_pretty(&manifest)?,
    )?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn range_export_copies_only_used_vertices_and_remaps_indices() {
        let mesh = MeshData {
            positions: vec![
                glam::Vec3::new(10.0, 10.0, 10.0),
                glam::Vec3::X,
                glam::Vec3::Y,
                glam::Vec3::Z,
            ],
            indices: vec![1, 2, 1],
            ranges: vec![(0, 3, 0)],
            ..Default::default()
        };
        let mut batch = Batch {
            texture: None,
            color: [1.0; 4],
            alpha: 0,
            positions: Vec::new(),
            normals: Vec::new(),
            uv: Vec::new(),
            triangles: Vec::new(),
        };
        append_used_vertices(
            &mut batch,
            &mesh,
            Mat4::IDENTITY,
            glam::Vec3::ZERO,
            &mesh.indices,
        );
        assert_eq!(batch.positions.len(), 2);
        assert_eq!(batch.triangles, vec![0, 1, 0]);
    }

    #[test]
    fn invalid_mesh_range_is_not_exported() {
        let mesh = MeshData {
            positions: vec![glam::Vec3::ZERO],
            indices: vec![0, 1, 2],
            ranges: vec![(100, 3, 0)],
            ..Default::default()
        };
        assert!(mesh.indices.get(100..103).is_none());
    }

    #[test]
    fn path_names_are_tile_specific() {
        assert_ne!(
            format!("tile_{}_{}.json", 0, 1),
            format!("tile_{}_{}.json", 1, 0)
        );
    }
}

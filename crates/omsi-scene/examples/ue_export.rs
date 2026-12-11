//! Run: cargo run -p omsi-scene --example ue_export -- --root "C:\\Games\\OMSI 2" --map maps/Grundorf/global.cfg --out C:\\omsi-ue-scene
//! This exports exclusively files from the user's local OMSI 2 installation.
use anyhow::{Context, Result, bail};
use std::path::PathBuf;

fn main() -> Result<()> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let value = |key: &str| -> Option<String> {
        args.windows(2).find(|a| a[0] == key).map(|a| a[1].clone())
    };
    let root = PathBuf::from(value("--root").context("missing --root OMSI 2 folder")?)
        .canonicalize()
        .context("OMSI 2 root does not exist")?;
    let map = PathBuf::from(value("--map").context("missing --map maps/.../global.cfg")?);
    let map = if map.is_absolute() {
        map
    } else {
        root.join(map)
    };
    let output = PathBuf::from(value("--out").context("missing --out export folder")?);
    let date: i32 = value("--date")
        .unwrap_or_else(|| "20200101".to_string())
        .parse()
        .context("bad YYYYMMDD")?;
    let radius: i32 = value("--radius")
        .unwrap_or_else(|| "0".to_string())
        .parse()
        .context("bad radius")?;
    if radius < 0 {
        bail!("radius must not be negative")
    }
    let world = omsi_scene::World::open(&root, &map, date)?;
    let tiles = world.select_tiles(None, None);
    let first = tiles
        .first()
        .context("real map contains no readable tiles")?;
    let x: i32 = value("--x")
        .map(|x| x.parse())
        .transpose()?
        .unwrap_or(first.0);
    let y: i32 = value("--y")
        .map(|y| y.parse())
        .transpose()?
        .unwrap_or(first.1);
    let selected = if args.iter().any(|v| v == "--all") {
        tiles
    } else {
        world.select_tiles(Some((x, y)), Some(radius))
    };
    if selected.is_empty() {
        bail!("no actual map tiles in the selected area")
    }
    omsi_scene::unreal_export::export_tiles(&world, &selected, &output)?;
    println!("Real OMSI tiles exported to {}", output.display());
    Ok(())
}

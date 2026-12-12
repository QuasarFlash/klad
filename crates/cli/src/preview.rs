use crate::layers;
use anyhow::{Context, Result};
use klad_brush::BrushSet;
use klad_core::bundle::{Bundle, write_atomic};
use klad_core::explorer;
use klad_core::here;
use klad_core::preview::{self, FOLDER, PREVIEW, PREVIEW_SIDE, THUMBNAIL, THUMBNAIL_SIDE};
use klad_render::{Frame, View, compose_view};
use std::path::{Path, PathBuf};

pub enum Done {
    Written(PathBuf),
    Unchanged(PathBuf),
}

fn scale(bundle: &Bundle, side: f32) -> f32 {
    let longest = bundle.doc.canvas.width.max(bundle.doc.canvas.height).max(1) as f32;
    match bundle.doc.pixel_art() && longest <= side {
        true => (side / longest).floor().clamp(1.0, 64.0),
        false => (side / longest).min(1.0),
    }
}

pub fn write(path: &Path, only_changed: bool) -> Result<Done> {
    if only_changed && !preview::stale(path) {
        return Ok(Done::Unchanged(path.to_path_buf()));
    }
    let bundle = Bundle::open(path)?;
    let fingerprint = here::fingerprint(&bundle.root);
    let frame = preview::frame(&bundle.doc);
    let loaded = layers::load(&bundle, frame, &BrushSet::for_bundle(&bundle)?, true)?;
    let folder = bundle.root.join(FOLDER);
    let render = |side: f32| {
        let view = View {
            scale: scale(&bundle, side),
            region: None,
            references: false,
        };
        compose_view(&bundle.doc, frame, &loaded.rasters, view, None, None)
    };
    let written = (|| -> Result<()> {
        write_atomic(&folder.join(PREVIEW), &render(PREVIEW_SIDE)?.png()?)?;
        write_atomic(&folder.join(THUMBNAIL), &render(THUMBNAIL_SIDE)?.png()?)?;
        if cfg!(windows) {
            let mut icon = square(&render(ICON_SIDE)?);
            explorer::show(&bundle.root, &explorer::ico(&icon.png()?, icon.width), fingerprint)?;
        }
        Ok(())
    })();
    written.with_context(|| format!("writing the preview of {}", bundle.root.display()))?;
    preview::made(&bundle.root, fingerprint)?;
    Ok(Done::Written(folder.join(PREVIEW)))
}

const ICON_SIDE: f32 = 256.0;

pub fn square(frame: &Frame) -> Frame {
    let side = frame.width.max(frame.height).max(1);
    let (left, top) = ((side - frame.width) / 2, (side - frame.height) / 2);
    let mut rgba = vec![0u8; (side * side * 4) as usize];
    (0..frame.height).for_each(|y| {
        let from = (y * frame.width * 4) as usize;
        let to = (((top + y) * side + left) * 4) as usize;
        let row = (frame.width * 4) as usize;
        rgba[to..to + row].copy_from_slice(&frame.rgba[from..from + row]);
    });
    Frame {
        width: side,
        height: side,
        rgba,
    }
}

pub fn drawings_in(folder: &Path) -> Result<Vec<PathBuf>> {
    let mut found: Vec<PathBuf> = std::fs::read_dir(folder)
        .with_context(|| format!("reading {}", folder.display()))?
        .flatten()
        .map(|entry| entry.path())
        .filter(|path| path.join("doc.json").is_file())
        .collect();
    found.sort();
    Ok(found)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_icon_is_the_picture_in_the_middle_of_a_clear_square() {
        let frame = Frame {
            width: 4,
            height: 2,
            rgba: [[200, 80, 40, 255]].repeat(8).concat(),
        };
        let icon = square(&frame);
        assert_eq!((icon.width, icon.height), (4, 4));
        let at = |x: u32, y: u32| icon.rgba[((y * 4 + x) * 4 + 3) as usize];
        assert_eq!([at(0, 0), at(3, 0), at(0, 1), at(3, 2), at(0, 3)], [0, 0, 255, 255, 0]);
        let tall = square(&Frame {
            width: 1,
            height: 3,
            rgba: [[1, 2, 3, 255]].repeat(3).concat(),
        });
        assert_eq!((tall.width, tall.rgba[4 * 4 + 3], tall.rgba[3 * 4 + 3]), (3, 255, 0));
    }
}

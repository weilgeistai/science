//! Built-in embedded textures (raw RGBA, no runtime image decoder needed).

use std::collections::HashMap;

use egui::{ColorImage, Context, TextureHandle, TextureId, TextureOptions};
use sci_core::{
    TEXTURE_DELTA_MAP, TEXTURE_LANDSCAPE, TEXTURE_WHALEFALL_BG, TEXTURE_WHALEFALL_CORAL,
    TEXTURE_WHALEFALL_CRAB, TEXTURE_WHALEFALL_HAGFISH, TEXTURE_WHALEFALL_SHARK,
    TEXTURE_WHALEFALL_TUBEWORM, TEXTURE_WHALEFALL_WHALE,
};

const LANDSCAPE_SIZE: usize = 512;
const LANDSCAPE_RGBA: &[u8] = include_bytes!("../assets/geocentric_landscape.rgba");
const DELTA_MAP_WIDTH: usize = 512;
const DELTA_MAP_HEIGHT: usize = 320;
const DELTA_MAP_RGBA: &[u8] = include_bytes!("../assets/delta_map.rgba");
const WHALEFALL_BG_WIDTH: usize = 256;
const WHALEFALL_BG_HEIGHT: usize = 160;
const WHALEFALL_BG_RGBA: &[u8] = include_bytes!("../assets/whalefall_bg.rgba");
const WHALEFALL_MEDALLION_SIZE: usize = 128;
const WHALEFALL_WHALE_RGBA: &[u8] = include_bytes!("../assets/whalefall_whale.rgba");
const WHALEFALL_SHARK_RGBA: &[u8] = include_bytes!("../assets/whalefall_shark.rgba");
const WHALEFALL_HAGFISH_RGBA: &[u8] = include_bytes!("../assets/whalefall_hagfish.rgba");
const WHALEFALL_CRAB_RGBA: &[u8] = include_bytes!("../assets/whalefall_crab.rgba");
const WHALEFALL_TUBEWORM_RGBA: &[u8] = include_bytes!("../assets/whalefall_tubeworm.rgba");
const WHALEFALL_CORAL_RGBA: &[u8] = include_bytes!("../assets/whalefall_coral.rgba");

fn texture_spec(name: &str) -> Option<(&'static [u8], usize, usize)> {
    match name {
        TEXTURE_LANDSCAPE => Some((LANDSCAPE_RGBA, LANDSCAPE_SIZE, LANDSCAPE_SIZE)),
        TEXTURE_DELTA_MAP => Some((DELTA_MAP_RGBA, DELTA_MAP_WIDTH, DELTA_MAP_HEIGHT)),
        TEXTURE_WHALEFALL_BG => Some((WHALEFALL_BG_RGBA, WHALEFALL_BG_WIDTH, WHALEFALL_BG_HEIGHT)),
        TEXTURE_WHALEFALL_WHALE => Some((
            WHALEFALL_WHALE_RGBA,
            WHALEFALL_MEDALLION_SIZE,
            WHALEFALL_MEDALLION_SIZE,
        )),
        TEXTURE_WHALEFALL_SHARK => Some((
            WHALEFALL_SHARK_RGBA,
            WHALEFALL_MEDALLION_SIZE,
            WHALEFALL_MEDALLION_SIZE,
        )),
        TEXTURE_WHALEFALL_HAGFISH => Some((
            WHALEFALL_HAGFISH_RGBA,
            WHALEFALL_MEDALLION_SIZE,
            WHALEFALL_MEDALLION_SIZE,
        )),
        TEXTURE_WHALEFALL_CRAB => Some((
            WHALEFALL_CRAB_RGBA,
            WHALEFALL_MEDALLION_SIZE,
            WHALEFALL_MEDALLION_SIZE,
        )),
        TEXTURE_WHALEFALL_TUBEWORM => Some((
            WHALEFALL_TUBEWORM_RGBA,
            WHALEFALL_MEDALLION_SIZE,
            WHALEFALL_MEDALLION_SIZE,
        )),
        TEXTURE_WHALEFALL_CORAL => Some((
            WHALEFALL_CORAL_RGBA,
            WHALEFALL_MEDALLION_SIZE,
            WHALEFALL_MEDALLION_SIZE,
        )),
        _ => None,
    }
}

/// Per-view cache of GPU textures loaded on first use.
#[derive(Default)]
pub struct TextureCache {
    handles: HashMap<String, TextureHandle>,
}

impl std::fmt::Debug for TextureCache {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("TextureCache")
            .field("loaded", &self.handles.keys().collect::<Vec<_>>())
            .finish()
    }
}

impl TextureCache {
    /// Returns the egui texture id for a built-in texture name, loading it on
    /// first request. Unknown names or corrupt data return `None`.
    pub fn texture_id(&mut self, ctx: &Context, name: &str) -> Option<TextureId> {
        if !self.handles.contains_key(name) {
            let (bytes, width, height) = texture_spec(name)?;
            if bytes.len() != width * height * 4 {
                return None;
            }
            let image = ColorImage::from_rgba_unmultiplied([width, height], bytes);
            let handle = ctx.load_texture(name, image, TextureOptions::LINEAR);
            self.handles.insert(name.to_owned(), handle);
        }
        self.handles.get(name).map(TextureHandle::id)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn embedded_textures_load_and_unknown_names_are_rejected() {
        assert_eq!(LANDSCAPE_RGBA.len(), LANDSCAPE_SIZE * LANDSCAPE_SIZE * 4);
        assert_eq!(DELTA_MAP_RGBA.len(), DELTA_MAP_WIDTH * DELTA_MAP_HEIGHT * 4);
        let ctx = Context::default();
        let mut cache = TextureCache::default();
        let mut loaded = Vec::new();
        let mut output = ctx.run_ui(egui::RawInput::default(), |ui| {
            loaded.push(cache.texture_id(ui.ctx(), TEXTURE_LANDSCAPE).is_some());
            loaded.push(cache.texture_id(ui.ctx(), TEXTURE_DELTA_MAP).is_some());
            loaded.push(cache.texture_id(ui.ctx(), TEXTURE_WHALEFALL_BG).is_some());
            loaded.push(
                cache
                    .texture_id(ui.ctx(), TEXTURE_WHALEFALL_WHALE)
                    .is_some(),
            );
            loaded.push(
                cache
                    .texture_id(ui.ctx(), TEXTURE_WHALEFALL_CORAL)
                    .is_some(),
            );
            assert!(cache.texture_id(ui.ctx(), "does_not_exist").is_none());
        });
        output.textures_delta.clear();
        assert!(loaded.iter().all(|ok| *ok));
    }
}

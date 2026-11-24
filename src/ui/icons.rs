use gpui_kit::*;
use std::borrow::Cow;

pub struct WinTtsAssets;

impl AssetSource for WinTtsAssets {
    fn load(&self, path: &str) -> gpui::Result<Option<Cow<'static, [u8]>>> {
        if path == "icons/biglexj-symbol.svg" {
            return Ok(Some(Cow::Borrowed(include_bytes!(
                "../../assets/branding/icons/biglexj-symbol-white.svg"
            ))));
        }
        gpui_kit::assets::AllAssets.load(path)
    }

    fn list(&self, path: &str) -> gpui::Result<Vec<SharedString>> {
        let mut items = gpui_kit::assets::AllAssets.list(path)?;
        if "icons/biglexj-symbol.svg".starts_with(path) {
            items.push("icons/biglexj-symbol.svg".into());
        }
        Ok(items)
    }
}

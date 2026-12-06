use gpui_kit::*;
use std::borrow::Cow;

const ABOUT_INFO_SVG: &[u8] = br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24"><path fill="currentColor" fill-rule="evenodd" d="M12 2C6.48 2 2 6.48 2 12s4.48 10 10 10 10-4.48 10-10S17.52 2 12 2zm1 15h-2v-6h2v6zm0-8h-2V7h2v2z"/></svg>"##;
const ABOUT_CLOCK_SVG: &[u8] = br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24"><path fill="currentColor" fill-rule="evenodd" d="M12 2C6.48 2 2 6.48 2 12s4.48 10 10 10 10-4.48 10-10S17.52 2 12 2zm3.55 13.8L11 13.07V7h1.5v5.25l3.82 2.29-.77 1.26z"/></svg>"##;
const ABOUT_HEART_SVG: &[u8] = br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24"><path fill="currentColor" d="M12 21.35l-1.45-1.32C5.4 15.36 2 12.28 2 8.5 2 5.42 4.42 3 7.5 3c1.74 0 3.41.81 4.5 2.09C13.09 3.81 14.76 3 16.5 3 19.58 3 22 5.42 22 8.5c0 3.78-3.4 6.86-8.55 11.54L12 21.35z"/></svg>"##;
const ABOUT_COFFEE_SVG: &[u8] = br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24"><path fill="currentColor" fill-rule="evenodd" d="M18.5 3H6c-1.1 0-2 .9-2 2v5.71c0 3.83 2.95 7.18 6.78 7.29 3.96.12 7.22-3.06 7.22-7v-1h.5c1.93 0 3.5-1.57 3.5-3.5S20.43 3 18.5 3zM16 5v3H6V5h10zm2.5 3H18V5h.5c.83 0 1.5.67 1.5 1.5S19.33 8 18.5 8zM4 19h16v2H4z"/></svg>"##;

const CUSTOM_ICONS: &[(&str, &[u8])] = &[
    (
        "icons/biglexj-symbol.svg",
        include_bytes!("../../assets/branding/icons/biglexj-symbol-white.svg"),
    ),
    ("icons/about-info.svg", ABOUT_INFO_SVG),
    ("icons/about-clock.svg", ABOUT_CLOCK_SVG),
    ("icons/about-heart.svg", ABOUT_HEART_SVG),
    ("icons/about-coffee.svg", ABOUT_COFFEE_SVG),
];

pub struct WinTtsAssets;

impl AssetSource for WinTtsAssets {
    fn load(&self, path: &str) -> gpui::Result<Option<Cow<'static, [u8]>>> {
        if let Some((_, bytes)) = CUSTOM_ICONS.iter().find(|(asset_path, _)| *asset_path == path) {
            return Ok(Some(Cow::Borrowed(bytes)));
        }
        gpui_kit::assets::AllAssets.load(path)
    }

    fn list(&self, path: &str) -> gpui::Result<Vec<SharedString>> {
        let mut items = gpui_kit::assets::AllAssets.list(path)?;
        for (asset_path, _) in CUSTOM_ICONS {
            if asset_path.starts_with(path) {
                items.push((*asset_path).into());
            }
        }
        Ok(items)
    }
}

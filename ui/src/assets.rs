use std::borrow::Cow;

use gpui::AssetSource;
use gpui::Result;
use gpui::SharedString;

use crate::icon::icon_prefix;

include!(concat!(env!("OUT_DIR"), "/icons.rs"));

pub fn icon_names() -> impl Iterator<Item = &'static str> {
    NAMES.iter().copied()
}

pub struct Assets;

impl AssetSource for Assets {
    fn load(&self, path: &str) -> Result<Option<Cow<'static, [u8]>>> {
        let prefix = icon_prefix();
        let name = path.strip_prefix(prefix.as_ref());
        Ok(ICONS
            .iter()
            .find(|(icon, _)| Some(*icon) == name)
            .map(|(_, bytes)| Cow::Borrowed(*bytes)))
    }

    fn list(&self, path: &str) -> Result<Vec<SharedString>> {
        let prefix = icon_prefix();
        Ok(ICONS
            .iter()
            .map(|(name, _)| format!("{prefix}{name}"))
            .filter(|candidate| candidate.starts_with(path))
            .map(SharedString::from)
            .collect())
    }
}

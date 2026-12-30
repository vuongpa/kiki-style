use std::borrow::Cow;

use gpui::AssetSource;
use gpui::Result;
use gpui::SharedString;

use crate::icon::icon_prefix;

macro_rules! icon_files {
    ($($name:literal => $file:literal),* $(,)?) => {
        const ICONS: &[(&str, &[u8])] = &[
            $(($name, include_bytes!(concat!("../assets/icons/", $file, ".svg")))),*
        ];
    };
}

icon_files! {
    "arc" => "arc",
    "check" => "check",
    "chevron-down" => "chevron-down",
    "circle-check" => "circle-check",
    "circle-x" => "circle-x",
    "close" => "x",
    "copy" => "copy",
    "inbox" => "inbox",
    "info" => "info",
    "plus" => "plus",
    "ring" => "ring",
    "search" => "search",
    "trash" => "trash",
    "triangle-alert" => "triangle-alert",
}

pub fn icon_names() -> impl Iterator<Item = &'static str> {
    ICONS.iter().map(|(name, _)| *name)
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

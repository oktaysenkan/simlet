use std::borrow::Cow;

use gpui_kit::*;

pub struct Assets;

impl AssetSource for Assets {
    fn load(&self, path: &str) -> Result<Option<Cow<'static, [u8]>>> {
        let icon: &'static [u8] = match path {
            "deui/phone.svg" => include_bytes!("../../../assets/icons/phone.svg"),
            _ => return assets::Assets.load(path),
        };
        Ok(Some(Cow::Borrowed(icon)))
    }

    fn list(&self, path: &str) -> Result<Vec<SharedString>> {
        assets::Assets.list(path)
    }
}

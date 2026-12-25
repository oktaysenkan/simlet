use gpui_kit::*;

pub const TEXT_XS: f32 = 12.;
pub const TEXT_SM: f32 = 13.;
pub const TEXT_BASE: f32 = 14.;
pub const TEXT_LG: f32 = 17.;

const FONT: &str = ".SystemUIFont";

pub trait Type: Styled + Sized {
    fn ui_text(self, size: f32) -> Self {
        self.font_family(FONT).font_weight(FontWeight::NORMAL).text_size(px(size))
    }
    fn ui_medium(self, size: f32) -> Self {
        self.font_family(FONT).font_weight(FontWeight::MEDIUM).text_size(px(size))
    }
    fn ui_semibold(self, size: f32) -> Self {
        self.font_family(FONT).font_weight(FontWeight::SEMIBOLD).text_size(px(size))
    }
}

impl<T: Styled> Type for T {}

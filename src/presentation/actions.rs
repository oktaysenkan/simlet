use gpui_kit::*;

actions!(sim, [Home, ChooseDevice, Quit]);

#[derive(Clone, PartialEq, Action)]
#[action(namespace = sim, no_json)]
pub struct ShowDevice {
    pub udid: String,
}

#[derive(PartialEq,Eq)]
pub enum Focus {
    Editor,
    Settings,
    SideBar,
    Cmd,
}

impl Focus {
    pub fn to_settings(&mut self) {
        *self = Self::Settings;
    }
    pub fn to_cmd(&mut self) {
        *self = Self::Cmd;
    }
    pub fn to_sidebar(&mut self) {
        *self = Self::SideBar;
    }
    pub fn to_editor(&mut self) {
        *self = Self::Editor;
    }
}

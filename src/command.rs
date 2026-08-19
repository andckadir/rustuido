use crossterm::event::KeyEvent;

pub enum Command {
    Quit,
    PreviousTask,
    NextTask,
    NewTask,
    DeleteTask,
    ToggleSideBar,
    ToggleSettings,
    ToggleCmd,
    Input(KeyEvent),
    SettingsUp,
    SettingsDown,
    SettingsRight,
    SettingsLeft,
    OpenTask,
    Copy,
    Paste,
}

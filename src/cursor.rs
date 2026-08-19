pub struct Cursor {
    x: u16,
    y: u16,
}

impl Cursor {
    pub fn new(x: u16, y: u16) -> Self {
        Self { x, y }
    }
    pub fn increase_x(&mut self) {
        self.x = self.x.saturating_add(1);
    }
    pub fn decrease_x(&mut self) {
        self.x = self.x.saturating_sub(1);
    }
    pub fn increase_y(&mut self) {
        self.y = self.y.saturating_add(1);
    }
    pub fn decrease_y(&mut self) {
        self.x = self.y.saturating_sub(1);
    }
    pub fn x(&self) -> u16 {
        self.x
    }
    pub fn y(&self) -> u16 {
        self.y
    }
}

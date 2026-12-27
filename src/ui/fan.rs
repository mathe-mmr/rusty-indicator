use crate::lminfo::Fan;

pub struct FanWidget {
    speed: u32,
    label: String
}

impl FanWidget {
    pub fn new(fan: &Fan) -> Self {
        Self {
            speed: fan.speed(),
            label: fan.label().clone(),
        }
    }
    pub fn update(&mut self, fan: &Fan) {
        self.speed = fan.speed();
    }
}
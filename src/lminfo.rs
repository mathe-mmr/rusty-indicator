use std::collections::HashSet;

use libmedium::{
    hwmon::async_hwmon::Hwmons, parse_hwmons_async, sensors::async_sensors::{AsyncSensor, fan::AsyncFanSensor}
};
use tracing::{instrument, warn};

pub struct LmInfo {
    hwmons: Hwmons,
    fans: Vec<Fan>,
    active_fans: HashSet<String>
}

impl LmInfo {
    #[instrument(name = "get_lminfo_crate", level = "warn")]
    pub async fn new() -> Option<Self> {
        let hwmons = match parse_hwmons_async().await {
            Ok(h) => h,
            Err(e ) => {
                warn!("Failed to get hwmons!: {}", e);
                return None;
            }
        };

        let fans: Vec<Fan> = Vec::new();

        let active_fans: HashSet<String> = HashSet::new();

        return Some(Self {
            hwmons,
            fans,
            active_fans
        })

    }
    pub async fn update_fans(&mut self) {
        let mut fans: Vec<Fan> = Vec::new();

        for hwmon in self.hwmons.iter() {
            for (i, fan) in hwmon.fans() {
                let fan_struct: Fan = match fan.read_input().await {
                    Ok(s) => Fan::new(fan.name().await.to_owned(), hwmon.name().to_owned(), s.as_rpm()),
                    Err(e) => {
                        warn!("Failed to get speed for fan: {}: {}", i, e);
                        continue;
                    }
                };

                if fan_struct.speed() != 0 {
                    self.active_fans.insert(fan_struct.label().to_owned());
                    fans.push(fan_struct);
                } else if self.active_fans.contains(fan_struct.label()) {
                    fans.push(fan_struct);
                } 
                else {
                    continue;
                }
                }
        }

        self.fans = fans;
    }
    pub fn fans(&self) -> &Vec<Fan> {
        return &self.fans;
    }
}

pub struct Fan {
    label: String,
    chip: String,
    speed: u32 // * YOU CAN'T HAVE A FAN AT 64 THOUSAND RPM, UPDATE: APPARENTLY THE CRATE SAYS SO
}

impl Fan {
    pub fn new(label: String, chip: String, speed: u32) -> Self {
        return Self {
            label,
            chip,
            speed
        }
    }
    pub fn label(&self) -> &String {
        return &self.label
    }
    pub fn chip(&self) -> &String {
        return &self.chip
    }
    pub fn speed(&self) -> u32 {
        return self.speed.to_owned();
    }
}
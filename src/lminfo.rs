use libmedium::{
    hwmon::async_hwmon::Hwmons, parse_hwmons_async, sensors::async_sensors::{AsyncSensor, fan::AsyncFanSensor}
};
use tracing::{instrument, warn};

pub struct LmInfo {
    hwmons: Hwmons,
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

        return Some(Self {
            hwmons
        })

    }
    pub async fn get_fans(&self) -> Vec<Fan> {
        let mut fans: Vec<Fan> = Vec::new();

        for hwmon in self.hwmons.iter() {
            for (i, fan) in hwmon.fans() {
                let fan_struct: Fan = match fan.read_input().await {
                    Ok(s) => Fan::new(fan.name().await.to_owned(), hwmon.name().to_owned(), s.as_rpm()),
                    Err(e) => {
                        warn!("Failed to get speed for fan: {}", i);
                        continue;
                    }
                };

                fans.push(fan_struct);
            }
        }

        return fans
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
}
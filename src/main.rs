use tracing::{instrument, warn, info};
use tracing_subscriber::{
    filter::EnvFilter, fmt::{self, fmt}, layer::SubscriberExt, util::SubscriberInitExt
};

mod systeminfo;
pub mod utils;

// #[tokio::main] // * let's not touch this for now...
#[instrument(level = "info", name = "main")]
fn main() {
    tracing_subscriber::registry().with(fmt::layer()).with(EnvFilter::from_default_env()).init();

    if cfg!(not(target_os = "linux")) {
        warn!("This system is not officially supported! It may not work");
    }

    let mut syst_info = systeminfo::SystemInfo::new();

    loop {
    }
}


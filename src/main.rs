use tracing::{instrument, warn, trace};
use tracing_subscriber::{
    filter::EnvFilter, fmt::{self, fmt}, layer::SubscriberExt, util::SubscriberInitExt
};

mod systeminfo;
pub mod utils;

// #[tokio::main] // * let's not touch this for now...
#[instrument(level = "trace", name = "main")]
fn main() {
    tracing_subscriber::registry().with(fmt::layer()).with(EnvFilter::from_default_env()).init();

    if cfg!(not(target_os = "linux")) {
        warn!("This system is not officially supported! It may not work");
    }

    let mut syst_info = systeminfo::SystemInfo::new();

    loop {
        syst_info.update();
        trace!("{} || RAM: {}/{} || Swap: {}/{}", syst_info.cpu.get_cpu_usage_string(), syst_info.ram.available_memory, syst_info.ram.total_memory, syst_info.swap.available_memory, syst_info.swap.total_memory);
    }
}


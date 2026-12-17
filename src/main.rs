use tracing_subscriber::{
    filter::EnvFilter, fmt::{self, fmt}, layer::SubscriberExt, util::SubscriberInitExt
};

mod systeminfo;
pub mod utils;

#[tokio::main]
async fn main() {
    tracing_subscriber::registry().with(fmt::layer()).with(EnvFilter::from_default_env()).init();
}

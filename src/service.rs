use spdlog::prelude::*;

pub fn run_service() {
    spdlog::default_logger().set_level_filter(LevelFilter::All);

    error!("not yet implemented");

    std::process::exit(1);
}
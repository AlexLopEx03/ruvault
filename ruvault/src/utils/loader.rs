use std::time::Duration;
use indicatif::ProgressBar;

pub fn loader() -> ProgressBar{
    let loader = ProgressBar::new_spinner();
    loader.enable_steady_tick(Duration::from_millis(50));
    loader
}
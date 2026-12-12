use alaydriem_headless_input::services::SettingsReader;
use headless_input_core::config::HeadlessConfig;

#[test]
fn unreadable_settings_give_the_defaults() {
    assert_eq!(SettingsReader::read("run = {"), HeadlessConfig::default());
}

#[test]
fn a_bad_duration_keeps_the_default() {
    let config = SettingsReader::read("run {\n  watchdog = \"soon\"\n}\n");
    assert_eq!(config.watchdog_ticks, HeadlessConfig::default().watchdog_ticks);
}

#[test]
fn every_value_is_read() {
    let text = "run {\n  goal_timeout = \"10s\"\n  watchdog = \"0.5s\"\n}\n\
                live {\n  idle = \"2s\"\n}\n\
                files {\n  folder = \"C:/runs\"\n}\n";
    let config = SettingsReader::read(text);
    assert_eq!(config.goal_timeout_ticks, 200);
    assert_eq!(config.watchdog_ticks, 10);
    assert_eq!(config.live_idle_ticks, 40);
    assert_eq!(config.files_folder, "C:/runs");
}

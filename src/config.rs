use cosmic_config::{Config, ConfigGet};
#[cfg(test)]
use std::path::Path;

const AUDIO_CONFIG: &str = "com.system76.CosmicAudio";
const AMPLIFICATION_SINK: &str = "amplification_sink";
const AMPLIFICATION_SOURCE: &str = "amplification_source";
const OSD_CONFIG: &str = "com.system76.CosmicOsd";
const OSD_CONFIG_VERSION: u64 = 1;

pub fn amplification_sink() -> bool {
    Config::new(AUDIO_CONFIG, 1)
        .ok()
        .and_then(|config| config.get::<bool>(AMPLIFICATION_SINK).ok())
        .unwrap_or(true)
}

pub fn amplification_source() -> bool {
    Config::new(AUDIO_CONFIG, 1)
        .ok()
        .and_then(|config| config.get::<bool>(AMPLIFICATION_SOURCE).ok())
        .unwrap_or(false)
}

/// Missing keys default to shown, matching upstream OSD behavior.
/// A present but unreadable key hides that OSD so a bad edit is obvious.
pub fn osd_enabled(key: &str) -> bool {
    match Config::new(OSD_CONFIG, OSD_CONFIG_VERSION) {
        Ok(config) => osd_enabled_in(&config, key),
        Err(why) => {
            log::error!("cosmic-osd config: {why}");
            true
        }
    }
}

fn osd_enabled_in(config: &Config, key: &str) -> bool {
    match config.get::<bool>(key) {
        Ok(value) => value,
        Err(why) if !why.is_err() => true,
        Err(why) => {
            log::error!("invalid cosmic-osd key {key}: {why}");
            false
        }
    }
}

#[cfg(test)]
fn osd_config_at(config_home: &Path) -> Config {
    Config::with_custom_path(OSD_CONFIG, OSD_CONFIG_VERSION, config_home.to_path_buf())
        .expect("custom cosmic-osd config")
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use std::path::PathBuf;
    use std::sync::atomic::{AtomicU64, Ordering};

    static NEXT: AtomicU64 = AtomicU64::new(0);

    fn temp_home() -> PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "cosmic-osd-config-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn write_key(config: &Config, key: &str, value: &str) {
        let path = config.user_path().expect("user config path").join(key);
        fs::write(path, value).unwrap();
    }

    #[test]
    fn missing_key_defaults_to_shown() {
        let home = temp_home();
        let config = osd_config_at(&home);
        assert!(osd_enabled_in(&config, "show_keyboard_layout_osd"));
        let _ = fs::remove_dir_all(home);
    }

    #[test]
    fn false_hides_only_that_key() {
        let home = temp_home();
        let config = osd_config_at(&home);
        write_key(&config, "show_keyboard_layout_osd", "false\n");
        write_key(&config, "show_volume_osd", "true\n");
        assert!(!osd_enabled_in(&config, "show_keyboard_layout_osd"));
        assert!(osd_enabled_in(&config, "show_volume_osd"));
        assert!(osd_enabled_in(&config, "show_brightness_osd"));
        let _ = fs::remove_dir_all(home);
    }

    #[test]
    fn invalid_key_hides_osd() {
        let home = temp_home();
        let config = osd_config_at(&home);
        write_key(&config, "show_keyboard_layout_osd", "False\n");
        assert!(!osd_enabled_in(&config, "show_keyboard_layout_osd"));
        let _ = fs::remove_dir_all(home);
    }
}

//! Settings that are kept between runs, in `~/.config/pekpinne/config.toml`.

use std::path::PathBuf;

use serde::{Deserialize, Serialize};

pub const PALETTE_SIZE: usize = 6;
pub const DEFAULT_PALETTE: [u32; PALETTE_SIZE] =
    [0xff3b30, 0xffcc00, 0x34c759, 0x0a84ff, 0xffffff, 0x000000];

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Config {
    /// Width of lines, ellipses and arrow shafts, in pixels.
    pub line_width: f32,
    /// Text height in pixels.
    pub text_size: f32,
    /// Font family for the text tool. Empty means the system default.
    pub font: String,
    /// The toolbox colours, as `#rrggbb`.
    pub colors: Vec<String>,
    /// Whether new figures fade away by themselves.
    pub fade: bool,
    /// How long a fading figure stays, in seconds.
    pub fade_seconds: f32,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            line_width: 4.0,
            text_size: 32.0,
            font: String::new(),
            colors: DEFAULT_PALETTE.iter().map(|c| format_color(*c)).collect(),
            fade: false,
            fade_seconds: 5.0,
        }
    }
}

impl Config {
    /// The colours as numbers. Missing or unreadable entries fall back to the
    /// default for that slot.
    pub fn palette(&self) -> [u32; PALETTE_SIZE] {
        let mut palette = DEFAULT_PALETTE;
        for (slot, text) in palette.iter_mut().zip(&self.colors) {
            if let Some(color) = parse_color(text) {
                *slot = color;
            }
        }
        palette
    }

    pub fn set_palette(&mut self, palette: [u32; PALETTE_SIZE]) {
        self.colors = palette.iter().map(|c| format_color(*c)).collect();
    }

    /// Reads the config file. A missing or broken file gives the defaults.
    pub fn load() -> Self {
        let Some(path) = path() else {
            return Self::default();
        };
        match std::fs::read_to_string(&path) {
            Ok(text) => toml::from_str::<Self>(&text)
                .map(Self::sanitized)
                .unwrap_or_else(|error| {
                    // Saving a setting will overwrite the file, so keep a
                    // copy for the user to repair.
                    let copy = path.with_extension("toml.broken");
                    let _ = std::fs::copy(&path, &copy);
                    eprintln!(
                        "pekpinne: ignoring {} (copy kept as {}): {error}",
                        path.display(),
                        copy.display()
                    );
                    Self::default()
                }),
            Err(_) => Self::default(),
        }
    }

    /// Brings numbers typed by hand into a usable range. Anything that is not
    /// a number (TOML allows `nan`) becomes the default.
    fn sanitized(mut self) -> Self {
        let defaults = Self::default();
        let limit = |value: f32, min: f32, max: f32, default: f32| {
            if value.is_finite() {
                value.clamp(min, max)
            } else {
                default
            }
        };
        self.line_width = limit(self.line_width, 1.0, 64.0, defaults.line_width);
        self.text_size = limit(self.text_size, 8.0, 400.0, defaults.text_size);
        self.fade_seconds = limit(self.fade_seconds, 1.0, 600.0, defaults.fade_seconds);
        self
    }

    pub fn save(&self) {
        let Some(path) = path() else {
            return;
        };
        let result = toml::to_string_pretty(self)
            .map_err(std::io::Error::other)
            .and_then(|text| {
                if let Some(dir) = path.parent() {
                    std::fs::create_dir_all(dir)?;
                }
                std::fs::write(&path, text)
            });
        if let Err(error) = result {
            eprintln!("pekpinne: could not save {}: {error}", path.display());
        }
    }
}

fn path() -> Option<PathBuf> {
    let base = std::env::var_os("XDG_CONFIG_HOME")
        .filter(|value| !value.is_empty())
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|home| PathBuf::from(home).join(".config")))?;
    Some(base.join("pekpinne").join("config.toml"))
}

fn parse_color(text: &str) -> Option<u32> {
    let hex = text.trim().strip_prefix('#')?;
    if hex.len() != 6 {
        return None;
    }
    u32::from_str_radix(hex, 16).ok()
}

fn format_color(color: u32) -> String {
    format!("#{color:06x}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_config_survives_a_round_trip() {
        let config = Config::default();
        let text = toml::to_string_pretty(&config).unwrap();
        assert_eq!(toml::from_str::<Config>(&text).unwrap(), config);
        assert_eq!(config.palette(), DEFAULT_PALETTE);
    }

    #[test]
    fn missing_keys_use_defaults() {
        let config: Config = toml::from_str("line_width = 8.0").unwrap();
        assert_eq!(config.line_width, 8.0);
        assert_eq!(config.text_size, 32.0);
        assert_eq!(config.palette(), DEFAULT_PALETTE);
    }

    #[test]
    fn bad_or_missing_colours_keep_the_default_for_that_slot() {
        let config: Config = toml::from_str(r##"colors = ["#112233", "nonsense"]"##).unwrap();
        let palette = config.palette();
        assert_eq!(palette[0], 0x112233);
        assert_eq!(palette[1..], DEFAULT_PALETTE[1..]);
    }

    #[test]
    fn numbers_out_of_range_are_limited_and_nan_becomes_the_default() {
        let config: Config =
            toml::from_str("line_width = -3.0\ntext_size = 9000.0\nfade_seconds = nan").unwrap();
        let config = config.sanitized();
        assert_eq!(config.line_width, 1.0);
        assert_eq!(config.text_size, 400.0);
        assert_eq!(config.fade_seconds, 5.0);
    }

    #[test]
    fn set_palette_writes_hex_strings() {
        let mut config = Config::default();
        config.set_palette([0xabcdef; PALETTE_SIZE]);
        assert_eq!(config.colors[0], "#abcdef");
    }
}

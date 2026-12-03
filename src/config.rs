use crate::args::Args;
use crate::error::{Error, Result};
use secrecy::SecretString;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::fs;

/// The top-level settings and any named alternatives in a configuration file.
#[derive(Default, Deserialize)]
pub(crate) struct ConfigFile {
    default_profile: Option<String>,
    #[serde(default)]
    profile: BTreeMap<String, Config>,
    #[serde(flatten)]
    base: Config,
}

impl ConfigFile {
    pub(crate) fn select(mut self, requested: Option<&str>) -> Result<Config> {
        match requested.or(self.default_profile.as_deref()) {
            Some(name) => self
                .profile
                .remove(name)
                .ok_or_else(|| Error::UnknownProfile(name.to_owned())),
            None => Ok(self.base),
        }
    }
}

/// Configuration values.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Config {
    /// Server configuration.
    #[serde(default)]
    pub server: ServerConfig,
    /// Paste configuration.
    #[serde(default)]
    pub paste: PasteConfig,
    /// Style configuration.
    pub style: Option<StyleConfig>,
}

/// Server configuration.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ServerConfig {
    /// Server address.
    pub address: String,
    /// Token for authentication, omitted when serializing the configuration.
    #[serde(skip_serializing)]
    pub auth_token: Option<SecretString>,
    /// A file containing the token for authentication.
    ///
    /// Leading and trailing whitespace will be trimmed.
    pub auth_token_file: Option<String>,
    /// Token for deleting files, omitted when serializing the configuration.
    #[serde(skip_serializing)]
    pub delete_token: Option<SecretString>,
    /// A file containing the token for deleting files.
    ///
    /// Leading and trailing whitespace will be trimmed.
    pub delete_token_file: Option<String>,
    /// Enable URL encoding for the /list endpoint.
    pub list_filenames_encoded: Option<bool>,
}

/// Paste configuration.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct PasteConfig {
    /// Whether if the file will disappear after being viewed once.
    pub oneshot: Option<bool>,
    /// Whether the file will be protected with a random password.
    pub protected: Option<bool>,
    /// Expiration time for the link.
    pub expire: Option<String>,
    /// Suffix to append to the uploaded URL (e.g. `?download=true`).
    pub url_suffix: Option<String>,
    /// Filename.
    #[serde(skip_deserializing)]
    pub filename: Option<String>,
}

/// Style configuration.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct StyleConfig {
    /// Whether if the output will be prettified.
    pub prettify: Option<bool>,
}

impl Config {
    /// Override the configuration file with arguments.
    pub fn update_from_args(&mut self, args: &Args) {
        if let Some(server_address) = &args.server {
            self.server.address = server_address.to_string();
        }
        if args.auth.is_some() {
            self.server.auth_token = args.auth.as_ref().cloned();
            if args.delete {
                self.server.delete_token = args.auth.as_ref().cloned();
            }
        }
        if args.oneshot {
            self.paste.oneshot = Some(true);
        }
        if args.protected {
            self.paste.protected = Some(true);
        }
        if args.expire.is_some() {
            self.paste.expire = args.expire.as_ref().cloned();
        }
        if args.filename.is_some() {
            self.paste.filename = args.filename.as_ref().cloned();
        }
        if args.prettify {
            self.style = Some(StyleConfig {
                prettify: Some(true),
            });
        }
        if args.list_filenames_encoded {
            self.server.list_filenames_encoded = Some(true);
        }
    }

    /// Parses the files referenced by [Config::auth_token_file] and [Config::delete_token_file].
    ///
    /// Updates the respective token variables with the contents of the files.
    pub fn parse_token_files(&mut self) {
        if let Some(path) = &self.server.auth_token_file {
            let path = shellexpand::tilde(path).to_string();
            match fs::read_to_string(path) {
                Ok(token) => self.server.auth_token = Some(token.trim().into()),
                Err(e) => eprintln!("Error while reading token file: {e}"),
            };
        };

        if let Some(path) = &self.server.delete_token_file {
            let path = shellexpand::tilde(path).to_string();
            match fs::read_to_string(path) {
                Ok(token) => self.server.delete_token = Some(token.trim().into()),
                Err(e) => eprintln!("Error while reading token file: {e}"),
            };
        };
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use secrecy::ExposeSecret;

    const PROFILES: &str = r#"
        default_profile = "work"
        [server]
        address = "https://legacy.example"
        auth_token = "legacy-token"
        [paste]
        oneshot = true
        [profile.work.server]
        address = "https://work.example"
        auth_token = "work-token"
        [profile.local.server]
        address = "http://localhost:8000"
    "#;

    #[test]
    fn default_profile_can_be_overridden_without_inheriting_other_tokens() {
        let file: ConfigFile = toml::from_str(PROFILES).expect("valid profiles");
        let work = file.select(None).expect("configured default");
        assert_eq!(work.server.address, "https://work.example");
        assert_eq!(
            work.server
                .auth_token
                .as_ref()
                .map(|token| token.expose_secret()),
            Some("work-token")
        );
        assert_eq!(work.paste.oneshot, None);

        let file: ConfigFile = toml::from_str(PROFILES).expect("valid profiles");
        let local = file.select(Some("local")).expect("explicit profile");
        assert_eq!(local.server.address, "http://localhost:8000");
        assert!(local.server.auth_token.is_none());
    }

    #[test]
    fn falls_back_to_top_level_settings_without_a_default_profile() {
        let source = r#"
            [server]
            address = "https://legacy.example"
            [paste]
            oneshot = true
            [profile.local.server]
            address = "http://localhost:8000"
        "#;
        let file: ConfigFile = toml::from_str(source).expect("valid profiles");
        let base = file.select(None).expect("top-level settings");

        assert_eq!(base.server.address, "https://legacy.example");
        assert_eq!(base.paste.oneshot, Some(true));
    }

    #[test]
    fn missing_profile_reports_its_name_even_with_top_level_settings() {
        let file: ConfigFile = toml::from_str(PROFILES).expect("valid profiles");
        assert!(
            matches!(file.select(Some("absent")), Err(Error::UnknownProfile(name)) if name == "absent")
        );
    }

    #[test]
    fn debug_masks_and_serialization_omits_tokens() {
        let cfg: Config = toml::from_str(
            r#"
                [server]
                address = "https://paste.example.com"
                auth_token = "auth-secret"
                delete_token = "delete-secret"

                [paste]
            "#,
        )
        .expect("configuration should deserialize");

        let debug = format!("{cfg:?}");
        let serialized = toml::to_string(&cfg).expect("configuration should serialize");

        for token in ["auth-secret", "delete-secret"] {
            assert!(!debug.contains(token));
            assert!(!serialized.contains(token));
        }
        assert!(debug.contains("[REDACTED]"));
    }

    #[test]
    /// Test that the token file is being properly processed.
    fn test_parse_token_files_no_whitespace() {
        let mut cfg = Config::default();
        let token = "KBRRHMxlJfFo1".to_string();

        cfg.server.auth_token_file = Some("tests/token_file_parsing/token.txt".to_string());
        cfg.parse_token_files();
        assert_eq!(
            cfg.server
                .auth_token
                .as_ref()
                .map(|token| token.expose_secret()),
            Some(token.as_str())
        );
    }

    #[test]
    /// Test that whitespace is being properly trimmed.
    fn test_parse_token_files_whitespaced() {
        let mut cfg = Config::default();
        let token = "nhJuLuY5vxUrO".to_string();

        cfg.server.auth_token_file =
            Some("tests/token_file_parsing/token_whitespaced.txt".to_string());
        cfg.parse_token_files();
        assert_eq!(
            cfg.server
                .auth_token
                .as_ref()
                .map(|token| token.expose_secret()),
            Some(token.as_str())
        );
    }

    #[test]
    fn parses_url_suffix_from_paste_config() {
        let cfg: Config = toml::from_str(
            r#"
                [server]
                address = "https://paste.example.com"

                [paste]
                url_suffix = "?download=true"
            "#,
        )
        .expect("configuration should deserialize");

        assert_eq!(cfg.paste.url_suffix.as_deref(), Some("?download=true"));
    }
}

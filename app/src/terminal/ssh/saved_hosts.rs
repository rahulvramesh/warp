use std::path::PathBuf;

use serde::{Deserialize, Serialize};

const DEFAULT_SSH_PORT: u16 = 22;

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SavedSshHostLaunchSource {
    WarpDrive,
    CommandPalette,
    Test,
}

impl SavedSshHostLaunchSource {
    pub fn telemetry_value(self) -> &'static str {
        match self {
            Self::WarpDrive => "warp_drive",
            Self::CommandPalette => "command_palette",
            Self::Test => "test",
        }
    }
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct SavedSshHost {
    pub display_name: String,
    pub hostname: String,
    pub username: Option<String>,
    #[serde(default = "default_ssh_port")]
    pub port: u16,
    pub identity_file: Option<PathBuf>,
    #[serde(default)]
    pub extra_options: Vec<SavedSshOption>,
    #[serde(skip_serializing, skip_deserializing, default)]
    pub password: Option<String>,
    #[serde(skip_serializing, skip_deserializing, default)]
    pub passphrase: Option<String>,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct SavedSshOption {
    pub key: String,
    pub value: String,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum SavedSshHostCommandError {
    MissingHostname,
    InvalidPort,
    InvalidOptionKey(String),
}

impl std::fmt::Display for SavedSshHostCommandError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::MissingHostname => write!(f, "SSH host is missing a hostname"),
            Self::InvalidPort => write!(f, "SSH host port must be greater than 0"),
            Self::InvalidOptionKey(key) => {
                write!(f, "SSH option key `{key}` contains unsupported characters")
            }
        }
    }
}

impl std::error::Error for SavedSshHostCommandError {}

impl SavedSshHost {
    pub fn new(display_name: impl Into<String>, hostname: impl Into<String>) -> Self {
        Self {
            display_name: display_name.into(),
            hostname: hostname.into(),
            username: None,
            port: DEFAULT_SSH_PORT,
            identity_file: None,
            extra_options: Vec::new(),
            password: None,
            passphrase: None,
        }
    }

    pub fn connection_label(&self) -> String {
        let destination = self.destination();
        if self.port == DEFAULT_SSH_PORT {
            destination
        } else {
            format!("{destination}:{}", self.port)
        }
    }

    pub fn destination(&self) -> String {
        match self
            .username
            .as_deref()
            .filter(|username| !username.trim().is_empty())
        {
            Some(username) => format!("{username}@{}", self.hostname.trim()),
            None => self.hostname.trim().to_owned(),
        }
    }

    pub fn ssh_command(&self) -> Result<String, SavedSshHostCommandError> {
        self.validate()?;

        let mut parts = vec!["ssh".to_owned()];
        if self.port != DEFAULT_SSH_PORT {
            parts.push("-p".to_owned());
            parts.push(self.port.to_string());
        }
        if let Some(identity_file) = self.identity_file.as_ref() {
            parts.push("-i".to_owned());
            parts.push(posix_single_quote(identity_file.to_string_lossy().as_ref()));
        }
        for option in &self.extra_options {
            validate_option_key(&option.key)?;
            parts.push("-o".to_owned());
            parts.push(posix_single_quote(&format!(
                "{}={}",
                option.key, option.value
            )));
        }
        parts.push(posix_single_quote(&self.destination()));
        Ok(parts.join(" "))
    }

    pub fn connection_command(&self) -> Result<String, SavedSshHostCommandError> {
        let label = self.connection_label();
        let ssh_command = self.ssh_command()?;
        Ok(format!(
            "printf '%s\\n' {}; {}",
            posix_single_quote(&format!("Connecting to {label}...")),
            ssh_command
        ))
    }

    fn validate(&self) -> Result<(), SavedSshHostCommandError> {
        if self.hostname.trim().is_empty() {
            return Err(SavedSshHostCommandError::MissingHostname);
        }
        if self.port == 0 {
            return Err(SavedSshHostCommandError::InvalidPort);
        }
        for option in &self.extra_options {
            validate_option_key(&option.key)?;
        }
        Ok(())
    }
}

fn default_ssh_port() -> u16 {
    DEFAULT_SSH_PORT
}

fn validate_option_key(key: &str) -> Result<(), SavedSshHostCommandError> {
    if key
        .chars()
        .all(|ch| ch.is_ascii_alphanumeric() || matches!(ch, '-' | '_'))
        && !key.is_empty()
    {
        Ok(())
    } else {
        Err(SavedSshHostCommandError::InvalidOptionKey(key.to_owned()))
    }
}

fn posix_single_quote(value: &str) -> String {
    format!("'{}'", value.replace('\'', "'\\''"))
}

#[cfg(test)]
#[path = "saved_hosts_tests.rs"]
mod tests;

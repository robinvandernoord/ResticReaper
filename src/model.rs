use crate::error::ReaperError;
use opendal::Operator;
use serde::{Deserialize, Serialize};
use std::fmt::{Display, Formatter};
use std::str::FromStr;

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum WipeBackend {
    S3,
    Swift,
    Sftp,
    Local,
}

impl WipeBackend {
    pub const fn as_str(&self) -> &'static str {
        match self {
            Self::S3 => "s3",
            Self::Swift => "swift",
            Self::Sftp => "sftp",
            Self::Local => "local",
        }
    }
}

impl Display for WipeBackend {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

impl FromStr for WipeBackend {
    type Err = String;

    fn from_str(name: &str) -> Result<Self, Self::Err> {
        match name.trim().to_ascii_lowercase().as_str() {
            "s3" => Ok(Self::S3),
            "swift" => Ok(Self::Swift),
            "sftp" => Ok(Self::Sftp),
            "local" => Ok(Self::Local),
            other => Err(format!("unsupported backend `{other}`")),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WipeOptions {
    pub dry: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct S3Config {
    pub bucket: String,
    pub endpoint: String,
    pub access_key_id: String,
    pub secret_access_key: String,
    pub region: Option<String>,
    pub root: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SwiftConfig {
    pub endpoint: String,
    pub container: String,
    pub token: String,
    pub root: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SftpConfig {
    pub endpoint: String,
    pub user: String,
    pub key: String,
    pub root: Option<String>,
    pub known_hosts_strategy: Option<String>,
    pub enable_copy: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LocalConfig {
    pub root: String,
    pub atomic_write_dir: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum WipeConfig {
    S3(S3Config),
    Swift(SwiftConfig),
    Sftp(SftpConfig),
    Local(LocalConfig),
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WipeRequest {
    pub backend: WipeBackend,
    pub config: WipeConfig,
    pub options: WipeOptions,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
pub struct WipeOutcome {
    pub contents_deleted: bool,
    pub warnings: Vec<String>,
}

impl WipeOutcome {
    pub fn new() -> Self {
        Self {
            contents_deleted: false,
            warnings: Vec::new(),
        }
    }
}

impl WipeConfig {
    pub fn backend(&self) -> WipeBackend {
        match self {
            Self::S3(_) => WipeBackend::S3,
            Self::Swift(_) => WipeBackend::Swift,
            Self::Sftp(_) => WipeBackend::Sftp,
            Self::Local(_) => WipeBackend::Local,
        }
    }
}

impl TryInto<Operator> for WipeConfig {
    type Error = ReaperError;

    fn try_into(self) -> Result<Operator, Self::Error> {
        match &self {
            WipeConfig::S3(config) => config.try_into(),
            WipeConfig::Swift(config) => config.try_into(),
            WipeConfig::Sftp(config) => config.try_into(),
            WipeConfig::Local(config) => config.try_into(),
        }
    }
}

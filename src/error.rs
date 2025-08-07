use thiserror::Error;

#[derive(Debug, Error)]
pub enum DevAttachError {
    #[error("Docker connection failed: {0}\n\nTroubleshooting tips:\n• Make sure Docker is running (try 'docker ps')\n• Check if your user has permission to access Docker (try 'sudo docker ps')\n• On macOS, ensure Docker Desktop is started\n• On Linux, the Docker daemon might need to be started")]
    Docker(#[from] bollard::errors::Error),

    #[error("Git error: {0}")]
    Git(String),

    #[error("IDE error: {0}")]
    Ide(String),

    #[error("Config error: {0}")]
    Config(String),

    #[error("UI error: {0}")]
    Ui(String),

    #[error("No running containers found")]
    NoContainers,

    #[error("IDE not found: {0}")]
    IdeNotFound(String),

    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),

    #[error("Serialization error: {0}")]
    Serialization(#[from] toml::ser::Error),

    #[error("Deserialization error: {0}")]
    Deserialization(#[from] toml::de::Error),

    #[error("Dialoguer error: {0}")]
    Dialoguer(#[from] dialoguer::Error),
}

pub type Result<T> = std::result::Result<T, DevAttachError>;

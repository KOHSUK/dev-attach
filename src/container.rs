use crate::error::{DevAttachError, Result};
use bollard::container::{InspectContainerOptions, ListContainersOptions};
use bollard::models::ContainerSummary;
use bollard::Docker;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::Path;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Container {
    pub id: String,
    pub name: String,
    pub image: String,
    pub status: String,
}

pub struct ContainerManager {
    docker_client: Docker,
}

impl ContainerManager {
    pub fn new() -> Result<Self> {
        let docker_client = Self::connect_to_docker()?;
        Ok(Self { docker_client })
    }

    fn connect_to_docker() -> Result<Docker> {
        // Try multiple connection methods in order of preference
        let connection_methods = [
            Self::try_connect_local_defaults,
            Self::try_connect_unix_socket,
            Self::try_connect_docker_desktop_macos,
            Self::try_connect_tcp_localhost,
        ];

        let mut last_error = None;

        for connect_method in &connection_methods {
            match connect_method() {
                Ok(docker) => {
                    // Verify the connection by trying to ping
                    if Self::verify_docker_connection(&docker) {
                        return Ok(docker);
                    }
                }
                Err(err) => {
                    last_error = Some(err);
                }
            }
        }

        // If all connection methods failed, return a helpful error with debugging info
        let debug_info = Self::generate_debug_info();
        Err(DevAttachError::Docker(
            last_error.unwrap_or_else(||
                bollard::errors::Error::DockerResponseServerError {
                    status_code: 500,
                    message: format!("Failed to connect to Docker daemon using any available method.\n\nDebug Information:\n{debug_info}"),
                }
            )
        ))
    }

    fn try_connect_local_defaults() -> std::result::Result<Docker, bollard::errors::Error> {
        Docker::connect_with_local_defaults()
    }

    fn try_connect_unix_socket() -> std::result::Result<Docker, bollard::errors::Error> {
        let socket_paths = [
            "/var/run/docker.sock",
            "/run/docker.sock",
            "/tmp/docker.sock",
        ];

        for socket_path in &socket_paths {
            if Path::new(socket_path).exists() {
                if let Ok(docker) = Docker::connect_with_socket_defaults() {
                    return Ok(docker);
                }
            }
        }

        Err(bollard::errors::Error::DockerResponseServerError {
            status_code: 404,
            message: "No accessible Unix socket found".to_string(),
        })
    }

    fn try_connect_docker_desktop_macos() -> std::result::Result<Docker, bollard::errors::Error> {
        // Docker Desktop on macOS uses a different socket path
        let home_docker_path = format!(
            "{}/.docker/run/docker.sock",
            std::env::var("HOME").unwrap_or_default()
        );
        let macos_paths = [
            "/Users/Shared/Docker/docker.sock",
            "/var/run/docker.sock.raw",
            home_docker_path.as_str(),
        ];

        for socket_path in &macos_paths {
            if Path::new(socket_path).exists() {
                if let Ok(docker) =
                    Docker::connect_with_unix(socket_path, 120, bollard::API_DEFAULT_VERSION)
                {
                    return Ok(docker);
                }
            }
        }

        Err(bollard::errors::Error::DockerResponseServerError {
            status_code: 404,
            message: "Docker Desktop socket not found on macOS".to_string(),
        })
    }

    fn try_connect_tcp_localhost() -> std::result::Result<Docker, bollard::errors::Error> {
        // Try connecting via TCP (useful for remote Docker or Docker Machine)
        Docker::connect_with_http_defaults()
    }

    fn verify_docker_connection(docker: &Docker) -> bool {
        // Use blocking ping since this is during initialization
        tokio::task::block_in_place(|| {
            let rt = tokio::runtime::Handle::current();
            rt.block_on(async { docker.ping().await.is_ok() })
        })
    }

    pub fn show_docker_debug_info() {
        println!("Docker Connection Debug Information:");
        println!("=====================================");
        println!("{}", Self::generate_debug_info());
    }

    fn generate_debug_info() -> String {
        let mut debug_info = Vec::new();

        // Check if Docker command is available
        let docker_cmd_status = std::process::Command::new("docker")
            .arg("--version")
            .output()
            .map(|output| output.status.success())
            .unwrap_or(false);

        debug_info.push(format!("• Docker command available: {}", docker_cmd_status));

        // Check various socket paths
        let socket_paths = [
            "/var/run/docker.sock",
            "/run/docker.sock",
            "/tmp/docker.sock",
            "/Users/Shared/Docker/docker.sock",
        ];

        for socket_path in &socket_paths {
            let exists = Path::new(socket_path).exists();
            debug_info.push(format!("• Socket {} exists: {}", socket_path, exists));
        }

        // Check home directory docker socket
        if let Ok(home) = std::env::var("HOME") {
            let home_socket = format!("{}/.docker/run/docker.sock", home);
            let exists = Path::new(&home_socket).exists();
            debug_info.push(format!("• Socket {} exists: {}", home_socket, exists));
        }

        // Check environment variables
        if let Ok(docker_host) = std::env::var("DOCKER_HOST") {
            debug_info.push(format!("• DOCKER_HOST: {}", docker_host));
        } else {
            debug_info.push("• DOCKER_HOST: not set".to_string());
        }

        // Operating system info
        debug_info.push(format!("• OS: {}", std::env::consts::OS));

        debug_info.join("\n")
    }

    pub async fn list_running_containers(&self) -> Result<Vec<Container>> {
        let mut filters = HashMap::new();
        filters.insert("status".to_string(), vec!["running".to_string()]);

        let options = Some(ListContainersOptions {
            all: false,
            filters,
            ..Default::default()
        });

        let containers = self.docker_client.list_containers(options).await?;

        if containers.is_empty() {
            return Err(DevAttachError::NoContainers);
        }

        let mut result = Vec::new();
        for container in containers {
            if let Some(container_info) = self.convert_container_summary(container) {
                result.push(container_info);
            }
        }

        Ok(result)
    }

    pub async fn inspect_container(
        &self,
        id: &str,
    ) -> Result<bollard::models::ContainerInspectResponse> {
        let options = Some(InspectContainerOptions { size: false });

        let container_info = self.docker_client.inspect_container(id, options).await?;
        Ok(container_info)
    }

    fn convert_container_summary(&self, summary: ContainerSummary) -> Option<Container> {
        let id = summary.id?;
        let names = summary.names?;
        let name = names.first()?.trim_start_matches('/').to_string();
        let image = summary.image?;
        let status = summary.status?;

        Some(Container {
            id,
            name,
            image,
            status,
        })
    }
}

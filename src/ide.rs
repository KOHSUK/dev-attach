use crate::config::Config;
use crate::error::{DevAttachError, Result};
use serde::{Deserialize, Serialize};
use serde_json::json;
use std::process::Stdio;
use tokio::io::AsyncReadExt;
use tokio::process::Command;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum IdeType {
    VSCode,
    Cursor,
    Custom(String),
}

impl IdeType {
    pub fn command_name(&self) -> &str {
        match self {
            IdeType::VSCode => "code",
            IdeType::Cursor => "cursor",
            IdeType::Custom(name) => name,
        }
    }

    pub fn display_name(&self) -> String {
        match self {
            IdeType::VSCode => "Visual Studio Code".to_string(),
            IdeType::Cursor => "Cursor".to_string(),
            IdeType::Custom(name) => name.clone(),
        }
    }
}

pub struct IdeManager {
    config: Config,
}

impl IdeManager {
    pub fn new(config: Config) -> Self {
        Self { config }
    }

    pub async fn detect_available_ides(&self) -> Vec<IdeType> {
        let mut available_ides = Vec::new();

        let ide_types = vec![IdeType::VSCode, IdeType::Cursor];

        for ide_type in ide_types {
            if self.is_ide_available(ide_type.command_name()).await {
                available_ides.push(ide_type);
            }
        }

        for (name, _) in &self.config.ide_commands {
            if name != "code" && name != "cursor" {
                if self.is_ide_available(name).await {
                    available_ides.push(IdeType::Custom(name.clone()));
                }
            }
        }

        available_ides
    }

    pub fn generate_attach_command(
        &self,
        ide: &IdeType,
        container_id: &str,
        path: &str,
    ) -> Result<String> {
        self.generate_attach_command_with_file(ide, container_id, path, None)
    }

    pub fn generate_attach_command_with_file(
        &self,
        ide: &IdeType,
        container_id: &str,
        path: &str,
        file_path: Option<&str>,
    ) -> Result<String> {
        let command_name = ide.command_name();
        
        // Determine the appropriate command based on whether we're opening a file or folder
        let base_command = if file_path.is_some() {
            // For file opening, use --file-uri flag
            self.config
                .ide_commands
                .get(command_name)
                .map(|cmd| cmd.replace("--folder-uri", "--file-uri"))
                .unwrap_or_else(|| format!("{} --file-uri", command_name))
        } else {
            // For folder opening, use existing behavior
            self.config
                .ide_commands
                .get(command_name)
                .cloned()
                .unwrap_or_else(|| format!("{} --folder-uri", command_name))
        };

        // Create the container configuration JSON according to VSCode Remote Container specification
        let container_config = json!({
            "settingType": "container",
            "containerId": container_id
        });

        // Convert to string and encode with HEX (not Base64)
        let config_json = container_config.to_string();
        let hex_encoded_config = hex::encode(config_json.as_bytes());

        // Build the URI according to VSCode Remote Container format
        let target_path = file_path.unwrap_or(path);
        let container_uri = format!(
            "vscode-remote://attached-container+{}/{}",
            hex_encoded_config,
            target_path.trim_start_matches('/')
        );

        Ok(format!("{} \"{}\"", base_command, container_uri))
    }

    pub async fn launch_ide(&self, command: &str) -> Result<()> {
        println!("Launching IDE with command: {}", command);

        // Parse command more carefully to handle quoted arguments
        let parts = self.parse_command(command)?;
        if parts.is_empty() {
            return Err(DevAttachError::Ide("Empty command".to_string()));
        }

        let mut cmd = Command::new(&parts[0]);
        if parts.len() > 1 {
            cmd.args(&parts[1..]);
        }

        // Launch IDE in background (don't wait for it to finish)
        let mut child = cmd.stdout(Stdio::piped()).stderr(Stdio::piped()).spawn()?;

        // Give the IDE more time to start and process the remote container connection
        tokio::time::sleep(tokio::time::Duration::from_millis(2000)).await;

        match child.try_wait()? {
            Some(status) if !status.success() => {
                // IDE exited with error - try to read stderr for details
                if let Some(mut stderr) = child.stderr.take() {
                    let mut error_output = String::new();
                    // Try to read some error output, but don't block if there's nothing
                    tokio::time::timeout(
                        tokio::time::Duration::from_millis(100),
                        stderr.read_to_string(&mut error_output),
                    )
                    .await
                    .ok();

                    if !error_output.is_empty() {
                        return Err(DevAttachError::Ide(format!(
                            "IDE exited with status: {}\nError output: {}",
                            status,
                            error_output.trim()
                        )));
                    }
                }
                return Err(DevAttachError::Ide(format!(
                    "IDE exited with status: {}",
                    status
                )));
            }
            Some(_) => {
                // IDE exited successfully (probably opened and detached)
                println!("✅ IDE launched successfully");
            }
            None => {
                // IDE is still running, which is expected for container attachment
                println!("✅ IDE is running and attempting container attachment");
            }
        }

        Ok(())
    }

    fn parse_command(&self, command: &str) -> Result<Vec<String>> {
        let mut parts = Vec::new();
        let mut current_part = String::new();
        let mut in_quotes = false;
        let mut chars = command.chars().peekable();

        while let Some(ch) = chars.next() {
            match ch {
                '"' if !in_quotes => {
                    in_quotes = true;
                }
                '"' if in_quotes => {
                    in_quotes = false;
                }
                ' ' if !in_quotes => {
                    if !current_part.is_empty() {
                        parts.push(current_part.clone());
                        current_part.clear();
                    }
                }
                _ => {
                    current_part.push(ch);
                }
            }
        }

        if !current_part.is_empty() {
            parts.push(current_part);
        }

        Ok(parts)
    }

    async fn is_ide_available(&self, command_name: &str) -> bool {
        Command::new("which")
            .arg(command_name)
            .output()
            .await
            .map(|output| output.status.success())
            .unwrap_or(false)
    }
}

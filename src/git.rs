use crate::error::Result;
use serde::{Deserialize, Serialize};
use tokio::process::Command;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WorkspaceFolder {
    pub path: String,
    pub branch: Option<String>,
    pub commit: Option<String>,
    pub is_git_repo: bool,
    pub folder_type: FolderType,
    pub matched_file_path: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum FolderType {
    GitRepository,
    RegularFolder,
    Worktree,
}

pub struct GitManager;

impl GitManager {
    pub fn new() -> Self {
        Self
    }

    pub async fn find_folders_in_container(
        &self,
        container_id: &str,
        base_path: Option<&str>,
        search_patterns: &[String],
    ) -> Result<Vec<WorkspaceFolder>> {
        let search_path = base_path.unwrap_or("/");

        // First, try to find git worktrees for backward compatibility
        let worktrees = self
            .find_worktrees_in_container_legacy(container_id)
            .await?;
        if !worktrees.is_empty() {
            return Ok(worktrees);
        }

        // If no worktrees found, search for folders with potential development content
        self.find_development_folders(container_id, search_path, search_patterns)
            .await
    }

    async fn find_worktrees_in_container_legacy(
        &self,
        container_id: &str,
    ) -> Result<Vec<WorkspaceFolder>> {
        let output = Command::new("docker")
            .args(&[
                "exec",
                container_id,
                "git",
                "worktree",
                "list",
                "--porcelain",
            ])
            .output()
            .await?;

        if !output.status.success() {
            return Ok(Vec::new());
        }

        let stdout = String::from_utf8_lossy(&output.stdout);
        self.parse_worktree_output(&stdout)
    }

    async fn find_development_folders(
        &self,
        container_id: &str,
        _search_path: &str,
        search_patterns: &[String],
    ) -> Result<Vec<WorkspaceFolder>> {
        let mut folders = Vec::new();

        // Common development directories to search
        let dev_paths = vec![
            "/app",
            "/workspace",
            "/workspaces",
            "/code",
            "/src",
            "/home",
            "/opt",
            "/usr/src",
            "/var/www",
        ];

        for path in &dev_paths {
            if self.path_exists_in_container(container_id, path).await? {
                let folder_info = self.analyze_folder(container_id, path).await?;
                folders.push(folder_info);

                // Search for subdirectories that might contain projects
                let subdirs = self.find_project_subdirectories(container_id, path).await?;
                folders.extend(subdirs);

                // Search for files matching the search patterns
                let files = self.find_files_by_patterns(container_id, path, search_patterns).await?;
                folders.extend(files);
            }
        }

        // Remove duplicates and sort by relevance
        folders.sort_by(|a, b| match (&a.folder_type, &b.folder_type) {
            (FolderType::GitRepository, _) => std::cmp::Ordering::Less,
            (_, FolderType::GitRepository) => std::cmp::Ordering::Greater,
            (FolderType::Worktree, _) => std::cmp::Ordering::Less,
            (_, FolderType::Worktree) => std::cmp::Ordering::Greater,
            _ => a.path.cmp(&b.path),
        });

        Ok(folders)
    }

    async fn find_files_by_patterns(
        &self,
        container_id: &str,
        parent_path: &str,
        patterns: &[String],
    ) -> Result<Vec<WorkspaceFolder>> {
        if patterns.is_empty() {
            return Ok(Vec::new());
        }

        let mut folders = Vec::new();

        for pattern in patterns {
            let output = Command::new("docker")
                .args(&[
                    "exec",
                    container_id,
                    "find",
                    parent_path,
                    "-maxdepth",
                    "3",
                    "-name",
                    pattern,
                    "-type",
                    "f",
                ])
                .output()
                .await?;

            if output.status.success() {
                let stdout = String::from_utf8_lossy(&output.stdout);
                for line in stdout.lines() {
                    if !line.trim().is_empty() {
                        let file_path = line.trim();
                        let dir_path = std::path::Path::new(file_path)
                            .parent()
                            .and_then(|p| p.to_str())
                            .unwrap_or(parent_path);

                        let mut folder_info = self.analyze_folder(container_id, dir_path).await?;
                        folder_info.matched_file_path = Some(file_path.to_string());
                        folders.push(folder_info);
                    }
                }
            }
        }

        Ok(folders)
    }

    async fn find_project_subdirectories(
        &self,
        container_id: &str,
        parent_path: &str,
    ) -> Result<Vec<WorkspaceFolder>> {
        let output = Command::new("docker")
            .args(&[
                "exec",
                container_id,
                "find",
                parent_path,
                "-maxdepth",
                "3",
                "-type",
                "d",
                "-name",
                ".git",
                "-o",
                "-name",
                "package.json",
                "-o",
                "-name",
                "Cargo.toml",
                "-o",
                "-name",
                "go.mod",
                "-o",
                "-name",
                "pom.xml",
                "-o",
                "-name",
                "requirements.txt",
                "-o",
                "-name",
                "setup.py",
            ])
            .output()
            .await?;

        if !output.status.success() {
            return Ok(Vec::new());
        }

        let stdout = String::from_utf8_lossy(&output.stdout);
        let mut folders = Vec::new();

        for line in stdout.lines() {
            let dir_path = if line.ends_with("/.git") {
                line.strip_suffix("/.git").unwrap_or(line)
            } else {
                std::path::Path::new(line)
                    .parent()
                    .and_then(|p| p.to_str())
                    .unwrap_or(line)
            };

            if dir_path != parent_path {
                let folder_info = self.analyze_folder(container_id, dir_path).await?;
                folders.push(folder_info);
            }
        }

        Ok(folders)
    }

    async fn analyze_folder(&self, container_id: &str, path: &str) -> Result<WorkspaceFolder> {
        // Check if it's a git repository
        let is_git = self
            .path_exists_in_container(container_id, &format!("{}/.git", path))
            .await?;

        let (branch, commit, folder_type) = if is_git {
            let branch = self.get_git_branch(container_id, path).await.ok();
            let commit = self.get_git_commit(container_id, path).await.ok();
            (branch, commit, FolderType::GitRepository)
        } else {
            (None, None, FolderType::RegularFolder)
        };

        Ok(WorkspaceFolder {
            path: path.to_string(),
            branch,
            commit,
            is_git_repo: is_git,
            folder_type,
            matched_file_path: None,
        })
    }

    async fn get_git_branch(&self, container_id: &str, path: &str) -> Result<String> {
        let output = Command::new("docker")
            .args(&[
                "exec",
                "-w",
                path,
                container_id,
                "git",
                "rev-parse",
                "--abbrev-ref",
                "HEAD",
            ])
            .output()
            .await?;

        if output.status.success() {
            Ok(String::from_utf8_lossy(&output.stdout).trim().to_string())
        } else {
            Err(crate::error::DevAttachError::Git(
                "Failed to get git branch".to_string(),
            ))
        }
    }

    async fn get_git_commit(&self, container_id: &str, path: &str) -> Result<String> {
        let output = Command::new("docker")
            .args(&[
                "exec",
                "-w",
                path,
                container_id,
                "git",
                "rev-parse",
                "--short",
                "HEAD",
            ])
            .output()
            .await?;

        if output.status.success() {
            Ok(String::from_utf8_lossy(&output.stdout).trim().to_string())
        } else {
            Err(crate::error::DevAttachError::Git(
                "Failed to get git commit".to_string(),
            ))
        }
    }

    pub async fn get_default_workspace_path(&self, container_id: &str) -> Result<String> {
        let common_paths = vec![
            "/app",        // 最も一般的なコンテナワークスペース
            "/workspace",  // Dev Container標準
            "/workspaces", // VSCode Remote Container標準
            "/code",       // コード専用ディレクトリ
            "/src",        // ソースコード
            "/home",       // ホームディレクトリ
        ];

        for path in common_paths {
            if self.path_exists_in_container(container_id, path).await? {
                println!("Using default workspace path: {}", path);
                return Ok(path.to_string());
            }
        }

        println!("No common workspace paths found, using root directory");
        Ok("/".to_string())
    }

    pub async fn path_exists_in_container(&self, container_id: &str, path: &str) -> Result<bool> {
        let output = Command::new("docker")
            .args(&["exec", container_id, "test", "-d", path])
            .output()
            .await?;

        Ok(output.status.success())
    }

    pub async fn validate_workspace_path(&self, container_id: &str, path: &str) -> Result<String> {
        // Check if the provided path exists
        if self.path_exists_in_container(container_id, path).await? {
            return Ok(path.to_string());
        }

        // If path doesn't exist, try to find a parent directory that does exist
        let mut current_path = std::path::Path::new(path);
        while let Some(parent) = current_path.parent() {
            let parent_str = parent.to_string_lossy();
            if parent_str == "/" {
                break;
            }

            if self
                .path_exists_in_container(container_id, &parent_str)
                .await?
            {
                println!(
                    "Path {} not found, using parent directory: {}",
                    path, parent_str
                );
                return Ok(parent_str.to_string());
            }
            current_path = parent;
        }

        // If nothing works, fall back to default
        println!("Path {} not accessible, falling back to default", path);
        self.get_default_workspace_path(container_id).await
    }

    pub fn parse_worktree_output(&self, output: &str) -> Result<Vec<WorkspaceFolder>> {
        let mut folders = Vec::new();
        let mut current_folder: Option<WorkspaceFolder> = None;

        for line in output.lines() {
            if line.starts_with("worktree ") {
                if let Some(folder) = current_folder.take() {
                    folders.push(folder);
                }

                let path = line.strip_prefix("worktree ").unwrap_or("").to_string();
                current_folder = Some(WorkspaceFolder {
                    path,
                    branch: None,
                    commit: None,
                    is_git_repo: true,
                    folder_type: FolderType::Worktree,
                    matched_file_path: None,
                });
            } else if line.starts_with("branch ") {
                if let Some(ref mut folder) = current_folder {
                    folder.branch = Some(
                        line.strip_prefix("branch ")
                            .unwrap_or("")
                            .trim()
                            .to_string(),
                    );
                }
            } else if line.starts_with("HEAD ") {
                if let Some(ref mut folder) = current_folder {
                    folder.commit = Some(line.strip_prefix("HEAD ").unwrap_or("").to_string());
                }
            }
        }

        if let Some(folder) = current_folder {
            folders.push(folder);
        }

        Ok(folders)
    }
}

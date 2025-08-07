use crate::error::Result;
use serde::{Deserialize, Serialize};
use tokio::process::Command;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Worktree {
    pub path: String,
    pub branch: String,
    pub commit: String,
    pub is_bare: bool,
}

pub struct GitManager;

impl GitManager {
    pub fn new() -> Self {
        Self
    }

    pub async fn find_worktrees_in_container(&self, container_id: &str) -> Result<Vec<Worktree>> {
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

    pub async fn get_default_workspace_path(&self, container_id: &str) -> Result<String> {
        let common_paths = vec![
            "/app",           // 最も一般的なコンテナワークスペース
            "/workspace",     // Dev Container標準
            "/workspaces",    // VSCode Remote Container標準
            "/code",          // コード専用ディレクトリ
            "/src",           // ソースコード
            "/home",          // ホームディレクトリ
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

    pub fn parse_worktree_output(&self, output: &str) -> Result<Vec<Worktree>> {
        let mut worktrees = Vec::new();
        let mut current_worktree: Option<Worktree> = None;

        for line in output.lines() {
            if line.starts_with("worktree ") {
                if let Some(worktree) = current_worktree.take() {
                    worktrees.push(worktree);
                }

                let path = line.strip_prefix("worktree ").unwrap_or("").to_string();
                current_worktree = Some(Worktree {
                    path,
                    branch: String::new(),
                    commit: String::new(),
                    is_bare: false,
                });
            } else if line.starts_with("branch ") {
                if let Some(ref mut worktree) = current_worktree {
                    worktree.branch = line
                        .strip_prefix("branch ")
                        .unwrap_or("")
                        .trim()
                        .to_string();
                }
            } else if line.starts_with("HEAD ") {
                if let Some(ref mut worktree) = current_worktree {
                    worktree.commit = line.strip_prefix("HEAD ").unwrap_or("").to_string();
                }
            } else if line == "bare" {
                if let Some(ref mut worktree) = current_worktree {
                    worktree.is_bare = true;
                }
            }
        }

        if let Some(worktree) = current_worktree {
            worktrees.push(worktree);
        }

        Ok(worktrees)
    }
}

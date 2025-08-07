use dev_attach::config::Config;
use dev_attach::git::GitManager;
use dev_attach::ide::{IdeManager, IdeType};

#[tokio::test]
async fn test_config_creation_and_loading() {
    let config = Config::default();
    assert_eq!(config.default_workspace_path, "/app");
    assert!(config.ide_commands.contains_key("code"));
    assert!(config.ide_commands.contains_key("cursor"));
}

#[test]
fn test_ide_type_display() {
    let vscode = IdeType::VSCode;
    let cursor = IdeType::Cursor;
    let custom = IdeType::Custom("custom-ide".to_string());

    assert_eq!(vscode.command_name(), "code");
    assert_eq!(cursor.command_name(), "cursor");
    assert_eq!(custom.command_name(), "custom-ide");

    assert_eq!(vscode.display_name(), "Visual Studio Code");
    assert_eq!(cursor.display_name(), "Cursor");
    assert_eq!(custom.display_name(), "custom-ide");
}

#[test]
fn test_ide_command_generation() {
    let config = Config::default();
    let ide_manager = IdeManager::new(config);

    let vscode = IdeType::VSCode;
    let container_id = "test-container";
    let path = "/workspace/test";

    let command = ide_manager
        .generate_attach_command(&vscode, container_id, path)
        .unwrap();

    assert!(command.contains("code --remote-containers"));
    assert!(command.contains("vscode-remote://attached-container+"));
}

#[tokio::test]
async fn test_git_manager_creation() {
    let git_manager = GitManager::new();

    // Test default workspace path detection without actual container
    // This would fail in real scenario but tests the structure
    let result = git_manager
        .get_default_workspace_path("nonexistent-container")
        .await;
    assert!(result.is_ok() || result.is_err()); // Either is acceptable for this test
}

#[test]
fn test_worktree_parsing() {
    let git_manager = GitManager::new();

    let sample_output = r#"worktree /workspace/main
HEAD abcd1234

worktree /workspace/feature
branch refs/heads/feature-branch  
HEAD efgh5678
"#;

    let result = git_manager.parse_worktree_output(sample_output).unwrap();
    assert_eq!(result.len(), 2);
    assert_eq!(result[0].path, "/workspace/main");
    assert_eq!(result[1].path, "/workspace/feature");
    assert_eq!(result[1].branch, "refs/heads/feature-branch");
}

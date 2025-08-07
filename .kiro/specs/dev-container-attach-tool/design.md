# Design Document

## Overview

dev-container-attach-toolは、Dockerコンテナとgit worktree環境でのIDE開発を簡素化するRust製CLIツールです。複雑なVSCode Remote Container接続コマンドを自動化し、インタラクティブなUIでコンテナとワークスペースを選択できます。

## Architecture

### High-Level Architecture

```mermaid
graph TB
    CLI[CLI Interface] --> CM[Container Manager]
    CLI --> GM[Git Manager]
    CLI --> IM[IDE Manager]
    CLI --> CFG[Config Manager]
    
    CM --> Docker[Docker API]
    GM --> Git[Git Commands]
    IM --> IDE[IDE Launch]
    CFG --> FS[File System]
    
    CLI --> UI[Interactive UI]
    UI --> Select[Selection Handler]
```

### Core Components

1. **CLI Interface** - コマンドライン引数解析とメインフロー制御
2. **Container Manager** - Dockerコンテナの検出・管理
3. **Git Manager** - Git worktreeの検出・管理
4. **IDE Manager** - IDE起動コマンドの生成・実行
5. **Config Manager** - 設定ファイルの読み書き
6. **Interactive UI** - ユーザー選択インターフェース

## Components and Interfaces

### 1. CLI Interface (`src/main.rs`, `src/cli.rs`)

```rust
#[derive(Parser)]
#[command(name = "dev-attach")]
#[command(about = "Attach to dev containers with IDE support")]
pub struct Cli {
    /// IDE to use (auto-detect if not specified)
    #[arg(short, long)]
    pub ide: Option<String>,
    
    /// Show verbose output
    #[arg(short, long)]
    pub verbose: bool,
    
    /// Dry run - show commands without executing
    #[arg(long)]
    pub dry_run: bool,
    
    /// Show config file location
    #[arg(long)]
    pub config: bool,
}
```

### 2. Container Manager (`src/container.rs`)

```rust
pub struct ContainerManager {
    docker_client: DockerClient,
}

pub struct Container {
    pub id: String,
    pub name: String,
    pub image: String,
    pub status: String,
}

impl ContainerManager {
    pub async fn list_running_containers(&self) -> Result<Vec<Container>>;
    pub async fn inspect_container(&self, id: &str) -> Result<ContainerInfo>;
}
```

### 3. Git Manager (`src/git.rs`)

```rust
pub struct GitManager;

pub struct Worktree {
    pub path: String,
    pub branch: String,
    pub commit: String,
}

impl GitManager {
    pub async fn find_worktrees_in_container(&self, container_id: &str) -> Result<Vec<Worktree>>;
    pub async fn get_default_workspace_path(&self, container_id: &str) -> Result<String>;
}
```

### 4. IDE Manager (`src/ide.rs`)

```rust
pub struct IdeManager {
    config: Config,
}

pub enum IdeType {
    VSCode,
    Cursor,
    Custom(String),
}

impl IdeManager {
    pub fn detect_available_ides(&self) -> Vec<IdeType>;
    pub fn generate_attach_command(&self, ide: &IdeType, container_id: &str, path: &str) -> String;
    pub async fn launch_ide(&self, command: &str) -> Result<()>;
}
```

### 5. Config Manager (`src/config.rs`)

```rust
#[derive(Serialize, Deserialize)]
pub struct Config {
    pub default_ide: Option<String>,
    pub default_workspace_path: String,
    pub ide_commands: HashMap<String, String>,
}

impl Config {
    pub fn load() -> Result<Self>;
    pub fn save(&self) -> Result<()>;
    pub fn get_config_path() -> PathBuf;
}
```

### 6. Interactive UI (`src/ui.rs`)

```rust
pub struct InteractiveUI;

impl InteractiveUI {
    pub fn select_container(&self, containers: &[Container]) -> Result<usize>;
    pub fn select_worktree(&self, worktrees: &[Worktree]) -> Result<Option<usize>>;
    pub fn select_ide(&self, ides: &[IdeType]) -> Result<usize>;
    pub fn confirm_command(&self, command: &str) -> Result<bool>;
}
```

## Data Models

### Container Information
```rust
pub struct Container {
    pub id: String,           // Docker container ID
    pub name: String,         // Container name
    pub image: String,        // Docker image name
    pub status: String,       // Running status
    pub created: DateTime<Utc>, // Creation time
}
```

### Git Worktree Information
```rust
pub struct Worktree {
    pub path: String,         // Absolute path in container
    pub branch: String,       // Git branch name
    pub commit: String,       // Current commit hash
    pub is_bare: bool,        // Is bare repository
}
```

### IDE Configuration
```rust
pub struct IdeConfig {
    pub command: String,      // IDE executable name
    pub args_template: String, // Command arguments template
    pub supported: bool,      // Is supported on current platform
}
```

## Error Handling

### Error Types
```rust
#[derive(Debug, thiserror::Error)]
pub enum DevAttachError {
    #[error("Docker error: {0}")]
    Docker(#[from] DockerError),
    
    #[error("Git error: {0}")]
    Git(String),
    
    #[error("IDE error: {0}")]
    Ide(String),
    
    #[error("Config error: {0}")]
    Config(#[from] ConfigError),
    
    #[error("UI error: {0}")]
    Ui(String),
    
    #[error("No running containers found")]
    NoContainers,
    
    #[error("IDE not found: {0}")]
    IdeNotFound(String),
}
```

### Error Handling Strategy
- すべてのエラーは適切なコンテキストと共にユーザーに表示
- 回復可能なエラーは代替手段を提示
- ログレベルに応じた詳細情報の出力
- Graceful degradation（git worktreeが無い場合はデフォルトパスを使用等）

## Testing Strategy

### Unit Tests
- 各コンポーネントの独立したテスト
- モックを使用したDocker API呼び出しのテスト
- 設定ファイルの読み書きテスト
- コマンド生成ロジックのテスト

### Integration Tests
- 実際のDockerコンテナを使用したエンドツーエンドテスト
- Git worktree環境でのテスト
- 複数IDE環境でのテスト

### Test Structure
```
tests/
├── unit/
│   ├── container_test.rs
│   ├── git_test.rs
│   ├── ide_test.rs
│   └── config_test.rs
├── integration/
│   ├── full_workflow_test.rs
│   └── docker_integration_test.rs
└── fixtures/
    ├── test_containers/
    └── test_configs/
```

## Implementation Details

### Docker Integration
- `bollard` crateを使用してDocker APIと通信
- 非同期処理でコンテナ情報を取得
- コンテナ内でのコマンド実行は`docker exec`を使用

### Git Worktree Detection
- コンテナ内で`git worktree list`コマンドを実行
- パース結果をWorktree構造体に変換
- エラー時はデフォルトパス（/app）を使用

### IDE Command Generation
- テンプレートベースのコマンド生成
- 設定可能なIDE固有のパラメータ
- HEX encoding処理の自動化

### Configuration Management
- TOML形式の設定ファイル
- XDG Base Directory仕様に準拠
- デフォルト設定の自動生成

### Dependencies
```toml
[dependencies]
clap = { version = "4.0", features = ["derive"] }
tokio = { version = "1.0", features = ["full"] }
bollard = "0.14"
serde = { version = "1.0", features = ["derive"] }
toml = "0.8"
thiserror = "1.0"
dialoguer = "0.11"
console = "0.15"
hex = "0.4"
```
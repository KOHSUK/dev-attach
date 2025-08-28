# CLAUDE.md

このファイルは、このリポジトリのコードを扱う際にClaude Code (claude.ai/code) にガイダンスを提供します。

## プロジェクト概要

dev-container-attach-tool（バイナリ名：`dev-attach`）は、Dockerコンテナ環境でのIDE開発を簡素化するRust製CLIツールです。VSCode Remote Containerの複雑な接続コマンドを自動化し、インタラクティブなUIでコンテナと開発ワークスペースを選択できます。コンテナ内の開発フォルダを自動検出し、Git情報やプロジェクトファイルを考慮した最適なワークスペース選択を提供します。

## 開発環境

このプロジェクトはRust devcontainer環境で開発されます：

- **環境**: Rust 1.x in Docker devcontainer（`mcr.microsoft.com/devcontainers/rust:1-1-bullseye`）
- **開発ツール**: Docker-in-Docker、GitHub CLI、Node.js、Claude Code CLI
- **IDE統合**: VSCode、Cursor等のIDEに対応
- **依存関係管理**: Cargo

## コマンド

### 開発コマンド
```bash
# ビルド
cargo build

# リリースビルド  
cargo build --release

# 開発モードで実行
cargo run

# 引数付きで実行
cargo run -- --help
cargo run -- --verbose
cargo run -- --dry-run
cargo run -- --file /path/to/workspace.code-workspace

# テスト実行
cargo test

# 単体テストのみ
cargo test --lib

# 統合テストのみ 
cargo test --test integration_test

# リンター実行
cargo clippy

# フォーマット
cargo fmt

# ドキュメント生成
cargo doc --open
```

### アプリケーションの診断・テスト機能
```bash
# 設定ファイルの場所を表示
cargo run -- --config

# Docker接続の診断情報
cargo run -- --docker-debug

# コンテナ一覧のテスト（非対話モード）
cargo run -- --test-containers

# フルワークフローのテスト（非対話モード）
cargo run -- --test-workflow
```

## アーキテクチャ

### コアコンポーネント（実装済み）

1. **メインフロー** (`src/main.rs`) - 非同期メインエントリーポイント、全体の制御フロー
2. **CLI Interface** (`src/cli.rs`) - clap使用のコマンドライン引数解析
3. **Container Manager** (`src/container.rs`) - bollardクレートでDocker APIとの通信
4. **Git Manager** (`src/git.rs`) - 開発フォルダの検索と管理（Git worktree、プロジェクトフォルダ、通常フォルダ）
5. **IDE Manager** (`src/ide.rs`) - IDE起動コマンドの生成と実行
6. **Config Manager** (`src/config.rs`) - TOML設定ファイルの読み書き
7. **Interactive UI** (`src/ui.rs`) - dialoguerを使用したユーザー選択インターフェース
8. **Error Handling** (`src/error.rs`) - thiserrorによる構造化されたエラー型

### アプリケーションフロー

1. CLI引数の解析（診断モード、直接ファイル指定のチェック）
2. 設定ファイルの読み込み（ローカル設定 → グローバル設定の優先順序）
3. Dockerコンテナの一覧取得と選択
4. ワークスペース/ファイルの検索と選択:
   - 直接ファイル指定（`--file`）の場合: ファイル存在確認
   - インタラクティブ選択の場合: フォルダ検索 + ファイルパターン検索
5. 利用可能IDEの検出と選択
6. IDE起動コマンドの生成と実行（フォルダ/ファイル自動判別）

### 重要な設計パターン

- **非同期処理**: tokio使用、Docker API通信の最適化
- **エラーハンドリング**: `Result<T, DevAttachError>`型でエラー伝播
- **設定管理**: ローカル設定優先のXDG Base Directory仕様準拠、TOML形式
- **CLI設計**: 豊富な診断オプション（`--docker-debug`, `--test-*`等）+ ファイル直接指定（`--file`）
- **智能フォルダ検索**: 開発ディレクトリとプロジェクトファイルの自動検出
- **後方互換性**: 既存のgit worktree機能 + 設定ファイル形式の下位互換性を維持
- **UI設計**: アイコンによるファイル/フォルダ識別、フルパス表示

### データ型とモデル

- **Container**: Docker コンテナ情報（id, name, image, status）
- **WorkspaceFolder**: ワークスペースフォルダ情報（path, branch, commit, folder_type, is_git_repo, matched_file_path）  
- **Config**: アプリケーション設定（default_ide, workspace_path, search_file_patterns, ide_commands）
- **IdeType**: サポートされるIDE種別の列挙型
- **FolderType**: フォルダ種別（GitRepository, RegularFolder, Worktree）

## テストとデバッグ

### 実装されたテスト機能

- **コンテナ接続テスト**: `--test-containers`で非対話モードでのコンテナ一覧取得
- **ワークフローテスト**: `--test-workflow`で全機能の統合テスト
- **Docker診断**: `--docker-debug`でDocker接続の詳細情報表示
- **ドライラン**: `--dry-run`で実際の実行なしにコマンド確認

### 開発時の考慮事項

- **パフォーマンス**: 起動時間1秒以内を目標
- **エラー表示**: ユーザーフレンドリーなエラーメッセージ
- **Docker統合**: Unix socket、Docker Desktop、TCP接続に対応
- **IDE統合**: HEXエンコーディングによるVSCode Remote Container URI生成
- **フォルダ検索**: 複数の開発ディレクトリパスと検索深度3での再帰的プロジェクト検出

### 開発フォルダ検索機能の詳細

#### 検索対象ディレクトリ
- `/app` - 最も一般的なコンテナワークスペース
- `/workspace` - Dev Container標準
- `/workspaces` - VSCode Remote Container標準  
- `/code` - コード専用ディレクトリ
- `/src` - ソースコード
- `/home` - ホームディレクトリ
- `/opt` - オプションソフトウェア
- `/usr/src` - システムソースコード
- `/var/www` - Webアプリケーション

#### プロジェクトファイル検出
- `.git` - Gitリポジトリ
- `package.json` - Node.js/npm
- `Cargo.toml` - Rust
- `go.mod` - Go
- `pom.xml` - Java/Maven
- `requirements.txt` - Python
- `setup.py` - Python

#### フォルダ種別の分類
- **GitRepository**: `.git`ディレクトリを持つGitリポジトリ（Git情報を表示）
- **Worktree**: Git worktree（後方互換性のため）
- **RegularFolder**: 通常のフォルダ

#### 後方互換性
既存のgit worktree機能は`find_worktrees_in_container_legacy()`として保持され、git worktreeが検出された場合は優先的に使用されます。

## 新機能の技術詳細（v0.1.0+）

### ファイル直接指定機能

#### CLI拡張
- `--file <PATH>` オプションを追加
- ファイル存在確認をコンテナ内で実行: `docker exec <container> test -f <file>`
- ディレクトリパスの自動抽出と検証

#### IDE起動コマンド自動判別
- `generate_attach_command_with_file()` メソッドで柔軟なコマンド生成
- ファイル指定時: `--file-uri` フラグを使用
- フォルダ指定時: `--folder-uri` フラグを使用（既存動作）

### 検索ファイルパターン機能

#### 設定拡張
- `search_file_patterns: Vec<String>` フィールド追加
- デフォルト値: `["*.code-workspace"]`
- serdeの`#[serde(default)]`で後方互換性確保

#### ファイル検索アルゴリズム
- `find_files_by_patterns()` メソッドによるglob検索
- 各開発ディレクトリで `find -name <pattern> -type f -maxdepth 3` を実行
- 検出されたファイルは `WorkspaceFolder.matched_file_path` に格納

### ローカル設定ファイル対応

#### 設定ファイル検索順序
```rust
// 1. ローカル設定（プロジェクト固有）
"./dev-attach/config.toml"

// 2. グローバル設定（ユーザー全体）  
"~/.config/dev-attach/config.toml"

// 3. XDG仕様準拠
"$XDG_CONFIG_HOME/dev-attach/config.toml"
```

### UI改善

#### 表示形式の統一
- ファイル: `📄 /full/path/to/file.code-workspace (branch)`
- フォルダ（Git）: `📁 /full/path/to/folder (branch)`  
- フォルダ（通常）: `📂 /full/path/to/folder`
- Worktree: `🌿 /full/path/to/worktree (branch)`

#### 実装上の改善点
- フルパス表示による明確性向上
- アイコンによる直感的な種別識別
- 括弧表記から統一されたパス表示への変更
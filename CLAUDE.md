# CLAUDE.md

このファイルは、このリポジトリのコードを扱う際にClaude Code (claude.ai/code) にガイダンスを提供します。

## プロジェクト概要

dev-container-attach-tool（バイナリ名：`dev-attach`）は、Dockerコンテナとgit worktree環境でのIDE開発を簡素化するRust製CLIツールです。VSCode Remote Containerの複雑な接続コマンドを自動化し、インタラクティブなUIでコンテナとワークスペースを選択できます。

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
4. **Git Manager** (`src/git.rs`) - Git worktreeの検出と管理
5. **IDE Manager** (`src/ide.rs`) - IDE起動コマンドの生成と実行
6. **Config Manager** (`src/config.rs`) - TOML設定ファイルの読み書き
7. **Interactive UI** (`src/ui.rs`) - dialoguerを使用したユーザー選択インターフェース
8. **Error Handling** (`src/error.rs`) - thiserrorによる構造化されたエラー型

### アプリケーションフロー

1. CLI引数の解析（診断モードのチェック）
2. 設定ファイルの読み込み
3. Dockerコンテナの一覧取得と選択
4. コンテナ内のGit worktreeの検出と選択
5. 利用可能IDEの検出と選択
6. IDE起動コマンドの生成と実行

### 重要な設計パターン

- **非同期処理**: tokio使用、Docker API通信の最適化
- **エラーハンドリング**: `Result<T, DevAttachError>`型でエラー伝播
- **設定管理**: XDG Base Directory仕様準拠、TOML形式
- **CLI設計**: 豊富な診断オプション（`--docker-debug`, `--test-*`等）

### データ型とモデル

- **Container**: Docker コンテナ情報（id, name, image, status）
- **Worktree**: Git worktree情報（path, branch, commit）  
- **Config**: アプリケーション設定（default_ide, workspace_path, ide_commands）
- **IdeType**: サポートされるIDE種別の列挙型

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
# dev-container-attach-tool

🚀 **Dockerコンテナ環境でのIDE開発を簡素化するRust製CLIツール**

VSCode Remote Containerの複雑な接続コマンドを自動化し、インタラクティブなUIでコンテナとワークスペースを選択できます。

## ✨ 主な機能

- 🐳 **起動中コンテナの自動検出** - 実行中のDockerコンテナを一覧表示し、選択可能
- 📁 **インテリジェントフォルダ検出** - コンテナ内の開発フォルダを自動検出し、Gitリポジトリ、プロジェクトフォルダ、通常フォルダを識別
- 🖥️ **複数IDE対応** - VSCode、Cursor等を自動検出し、お好みのIDEで起動
- ⚙️ **カスタマイズ可能な設定** - デフォルトIDE、パス設定等をTOMLで管理
- 📝 **詳細ログ機能** - verbose、dry-runモードでデバッグを支援
- ⚡ **高速起動** - リリースビルドで0.045秒での起動を実現

## 🎯 使用例

### 基本的な使用方法
```bash
# インタラクティブモードで実行
dev-attach

# 特定のIDEを指定
dev-attach --ide code

# 特定のワークスペースファイルを直接開く
dev-attach --file /path/to/workspace.code-workspace

# 実行予定のコマンドを確認（実行はしない）
dev-attach --dry-run

# 詳細ログ付きで実行
dev-attach --verbose
```

### 設定ファイルの確認
```bash
# 設定ファイルの場所を表示
dev-attach --config
```

## 🔧 インストール

### 必要要件
- Rust 1.70+
- Docker (実行中) - Docker Desktop (macOS/Windows) または Docker Engine (Linux)
- Git
- VSCode または Cursor (お好みのIDE)

#### Docker設定について
このツールは複数のDocker接続方法をサポートしています：
- **Unix socket**: `/var/run/docker.sock`, `/run/docker.sock` 等
- **Docker Desktop (macOS)**: `~/.docker/run/docker.sock`
- **TCP接続**: `DOCKER_HOST` 環境変数設定時

接続に問題がある場合は `--docker-debug` フラグで診断情報を確認できます。

### ビルドとインストール

1. **リポジトリのクローン**
```bash
git clone <repository-url>
cd dev-container-attach-tool
```

2. **リリースビルドの作成**
```bash
cargo build --release
```

3. **バイナリのインストール**
```bash
# システムのPATHにコピー
cp target/release/dev-attach /usr/local/bin/
# または
cargo install --path .
```

## 📖 詳細な使用方法

### コマンドラインオプション

```
dev-attach [OPTIONS]

OPTIONS:
    -i, --ide <IDE>         使用するIDE（未指定時は自動検出）
    -f, --file <FILE>       直接開くファイルパス（ワークスペースファイル等）
    -v, --verbose           詳細な出力を表示
        --dry-run           コマンドを表示するが実行しない
        --config            設定ファイルの場所を表示
        --docker-debug      Docker接続の診断情報を表示
        --test-containers   コンテナ一覧のテスト（非対話モード）
        --test-workflow     フルワークフローのテスト（非対話モード）
    -h, --help              ヘルプメッセージを表示
    -V, --version           バージョン情報を表示
```

### インタラクティブな操作フロー

1. **コンテナ選択**: 起動中のDockerコンテナから選択
2. **ワークスペース/ファイル選択**: 
   - 📁 **フォルダ**: Gitリポジトリやプロジェクトフォルダから選択
   - 📄 **ファイル**: `.code-workspace`等のワークスペースファイルから選択
   - フルパス表示でアイコンによる種別識別が可能
3. **IDE選択**: 複数のIDEが利用可能な場合は選択
4. **確認**: 実行予定のコマンドを確認後、IDEを起動（フォルダは`--folder-uri`、ファイルは`--file-uri`で起動）

### 設定ファイル

設定ファイルは以下の優先順序で検索・作成されます：
1. **ローカル設定**: `./.dev-attach/config.toml` (プロジェクト固有)
2. **グローバル設定**: `~/.config/dev-attach/config.toml` (ユーザー全体)
3. **カスタムパス**: `$XDG_CONFIG_HOME/dev-attach/config.toml`

**設定例：**
```toml
default_ide = "code"
default_workspace_path = "/app"
search_file_patterns = ["*.code-workspace", "*.sublime-workspace"]

[ide_commands]
code = "code --folder-uri"
cursor = "cursor --folder-uri"
custom-ide = "custom-ide --attach"
```

### 設定項目の説明

- `default_ide`: デフォルトで使用するIDE（code, cursor, custom-ide等）
- `default_workspace_path`: 開発フォルダが見つからない場合のデフォルトパス
- `search_file_patterns`: 自動検索するファイルのパターン（globパターン対応）
- `ide_commands`: IDE別のコマンドテンプレート（フォルダ用は`--folder-uri`、ファイル用は自動で`--file-uri`に変換）

## 🔍 対応IDE

- **Visual Studio Code** (`code`)
- **Cursor** (`cursor`)  
- **カスタムIDE** - 設定ファイルで追加可能

## 🌟 機能詳細

### Docker統合
- `bollard` crateを使用してDocker APIと直接通信
- 起動中コンテナの自動検出とメタデータ取得
- エラー時の適切なメッセージ表示

### 開発フォルダ検索
- 複数の開発ディレクトリパスを自動検索（`/app`, `/workspace`, `/workspaces`, `/code`, `/src`, etc.）
- プロジェクトファイルの検出（`package.json`, `Cargo.toml`, `go.mod`, `pom.xml`, etc.）
- Gitリポジトリの自動認識とブランチ、コミット情報の表示
- 後方互換性：既存のgit worktree機能をサポート

### IDE起動コマンド生成
- コンテナIDとパスのHEXエンコーディング
- VSCode Remote Container URI形式での起動
- IDE固有のパラメータのカスタマイズ

## 🧪 テスト

### テストの実行
```bash
# 全テストの実行
cargo test

# 単体テストのみ
cargo test --lib

# 統合テストのみ
cargo test --test integration_test

# ツール動作確認
dev-attach --test-containers    # コンテナ検出テスト
dev-attach --test-workflow      # フルワークフローテスト
dev-attach --docker-debug       # Docker接続診断
```

### テストカバレッジ
- 設定管理機能のテスト
- IDE検出とコマンド生成のテスト
- フォルダ検索とプロジェクト検出のテスト
- Git情報解析機能のテスト
- エラーハンドリングのテスト

## 🔧 トラブルシューティング

### Docker接続エラー
Docker接続に問題がある場合：

1. **診断情報を確認**
   ```bash
   dev-attach --docker-debug
   ```

2. **Dockerが動作しているか確認**
   ```bash
   docker ps
   ```

3. **macOSの場合**: Docker Desktopが起動していることを確認

4. **権限エラーの場合**:
   ```bash
   sudo usermod -aG docker $USER  # Linuxの場合
   # ログアウト・ログインが必要
   ```

### IDEが検出されない場合
```bash
# IDE実行ファイルが PATH にあるか確認
which code
which cursor

# 設定ファイルで手動設定
cat ~/.config/dev-attach/config.toml
```

## 🚀 パフォーマンス

- **起動時間**: 0.045秒（リリースビルド）
- **メモリ使用量**: 最小限
- **依存関係**: 軽量なRustクレートのみ使用

## 📁 プロジェクト構造

```
dev-container-attach-tool/
├── src/
│   ├── main.rs         # メインエントリーポイント
│   ├── lib.rs          # ライブラリ定義
│   ├── cli.rs          # CLIインターフェース
│   ├── config.rs       # 設定管理
│   ├── container.rs    # Docker管理
│   ├── git.rs          # Git worktree管理
│   ├── ide.rs          # IDE管理
│   ├── ui.rs           # インタラクティブUI
│   └── error.rs        # エラー管理
├── tests/
│   └── integration_test.rs # 統合テスト
├── Cargo.toml          # 依存関係定義
├── README.md           # このファイル
└── CLAUDE.md           # 開発ガイドライン
```

## 🛠️ 開発者向け情報

### 開発環境セットアップ
```bash
# 開発モードでの実行
cargo run -- --help

# コードフォーマット
cargo fmt

# リンター実行
cargo clippy

# ドキュメント生成
cargo doc --open
```

### アーキテクチャ

このツールは以下のコンポーネントで構成されています：

1. **CLI Interface** - コマンドライン引数解析とメインフロー制御
2. **Container Manager** - Dockerコンテナの検出・管理
3. **Git Manager** - 開発フォルダの検索・管理（Git worktree、プロジェクトフォルダ等）
4. **IDE Manager** - IDE起動コマンドの生成・実行
5. **Config Manager** - 設定ファイルの読み書き
6. **Interactive UI** - ユーザー選択インターフェース

### 主要依存関係
- `clap` - CLI引数解析
- `tokio` - 非同期ランタイム
- `bollard` - Docker API
- `serde` - シリアライゼーション
- `toml` - 設定ファイル
- `thiserror` - エラーハンドリング
- `dialoguer` - インタラクティブUI
- `console` - コンソール制御
- `hex` - HEXエンコーディング

## 🤝 コントリビューション

1. このリポジトリをフォーク
2. 機能ブランチを作成 (`git checkout -b feature/amazing-feature`)
3. 変更をコミット (`git commit -m 'Add amazing feature'`)
4. ブランチにプッシュ (`git push origin feature/amazing-feature`)
5. プルリクエストを作成

## 📝 ライセンス

このプロジェクトはMITライセンスの下で公開されています。

## 🙏 謝辞

- Docker APIとの統合に`bollard`クレートを使用
- インタラクティブUIに`dialoguer`クレートを使用
- 非同期処理に`tokio`ランタイムを使用

---

**dev-container-attach-tool**で、開発環境のセットアップを簡素化し、より効率的な開発体験を実現しましょう！
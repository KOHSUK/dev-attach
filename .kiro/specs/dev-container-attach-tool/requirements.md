# Requirements Document

## Introduction

開発者がdev containerとgit worktreeを利用した環境で、VSCodeやそのフォーク（Cursor等）のIDEに簡単にアタッチして作業を開始できるコマンドラインツールです。現在は複雑なコマンドとコンテナIDの手動調査が必要ですが、このツールによりインタラクティブな選択UIで簡単にアタッチできるようになります。

## Requirements

### Requirement 1

**User Story:** 開発者として、起動中のコンテナを簡単に選択してIDEにアタッチしたい。複雑なコマンドやコンテナIDを覚える必要がないようにしたい。

#### Acceptance Criteria

1. WHEN ツールを実行する THEN システムは起動中のDockerコンテナ一覧を表示する SHALL
2. WHEN コンテナ一覧が表示される THEN ユーザーはインタラクティブに選択できる SHALL
3. WHEN コンテナが選択される THEN システムは適切なIDEアタッチコマンドを生成・実行する SHALL
4. IF 起動中のコンテナが存在しない THEN システムは適切なエラーメッセージを表示する SHALL

### Requirement 2

**User Story:** 開発者として、コンテナ内のgit worktree環境から特定のワークツリーを選択して開きたい。複数のブランチで並行作業する際に効率的に切り替えたい。

#### Acceptance Criteria

1. WHEN コンテナが選択される THEN システムはコンテナ内のgit worktree一覧を検索する SHALL
2. IF git worktreeが存在する THEN システムはworktree一覧を表示する SHALL
3. WHEN worktree一覧が表示される THEN ユーザーはインタラクティブに選択できる SHALL
4. WHEN worktreeが選択される THEN システムは選択されたパスでIDEを開く SHALL
5. IF git worktreeが存在しない THEN システムはデフォルトパス（/app等）でIDEを開く SHALL

### Requirement 3

**User Story:** 開発者として、複数のIDE（VSCode、Cursor等）に対応したツールを使いたい。チームメンバーが異なるIDEを使用していても同じツールを利用したい。

#### Acceptance Criteria

1. WHEN ツールを実行する THEN システムは利用可能なIDE（code、cursor等）を検出する SHALL
2. IF 複数のIDEが利用可能 THEN システムはIDE選択オプションを提供する SHALL
3. WHEN IDEが選択される THEN システムは選択されたIDEで適切なアタッチコマンドを実行する SHALL
4. IF 対応IDEが見つからない THEN システムは適切なエラーメッセージを表示する SHALL

### Requirement 4

**User Story:** 開発者として、ツールの動作をカスタマイズしたい。デフォルトのIDE設定やパス設定を変更できるようにしたい。

#### Acceptance Criteria

1. WHEN ツールが初回実行される THEN システムは設定ファイルを作成する SHALL
2. WHEN 設定ファイルが存在する THEN システムは設定を読み込んで適用する SHALL
3. WHEN --config フラグが指定される THEN システムは設定ファイルの場所を表示する SHALL
4. IF 設定ファイルでデフォルトIDEが指定されている THEN システムはそのIDEを優先使用する SHALL

### Requirement 5

**User Story:** 開発者として、ツールの実行結果を確認したい。何が実行されたかログで確認し、問題があれば調査できるようにしたい。

#### Acceptance Criteria

1. WHEN ツールが実行される THEN システムは実行するコマンドを表示する SHALL
2. WHEN --verbose フラグが指定される THEN システムは詳細なログを出力する SHALL
3. WHEN --dry-run フラグが指定される THEN システムはコマンドを表示するが実行しない SHALL
4. IF エラーが発生する THEN システムは詳細なエラー情報を表示する SHALL

### Requirement 6

**User Story:** 開発者として、高速で使いやすいCLIツールを使いたい。起動が早く、直感的なインターフェースで操作したい。

#### Acceptance Criteria

1. WHEN ツールが起動される THEN システムは1秒以内に初期画面を表示する SHALL
2. WHEN インタラクティブ選択が表示される THEN システムはキーボードナビゲーション（矢印キー、Enter等）をサポートする SHALL
3. WHEN Ctrl+Cが押される THEN システムは適切に終了する SHALL
4. WHEN --help フラグが指定される THEN システムは使用方法を表示する SHALL
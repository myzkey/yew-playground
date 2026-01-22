# Yew Frontend Sample

RustのWebフロントエンドフレームワーク [Yew](https://yew.rs/) を使ったサンプルアプリケーションです。

## 機能

- **カウンター**: インクリメント/デクリメント/リセット機能
- **Todoリスト**: タスクの追加、完了チェック、削除機能

## 必要な環境

- Rust (rustup)
- wasm32-unknown-unknown ターゲット
- trunk (ビルドツール)

### セットアップ

```bash
# WASMターゲットの追加
rustup target add wasm32-unknown-unknown

# trunkのインストール
cargo install trunk
```

## 開発

### 開発サーバーの起動

```bash
trunk serve
```

http://127.0.0.1:8080 でアプリが起動します。ファイル変更時は自動でリロードされます。

### ビルド

```bash
trunk build
```

`dist/` ディレクトリに成果物が出力されます。

### リリースビルド

```bash
trunk build --release
```

## プロジェクト構成

```
.
├── Cargo.toml      # 依存関係
├── index.html      # HTMLエントリーポイント
├── src/
│   └── main.rs     # Yewコンポーネント
└── dist/           # ビルド出力
```

## 使用ライブラリ

- [yew](https://crates.io/crates/yew) - Rustフロントエンドフレームワーク
- [web-sys](https://crates.io/crates/web-sys) - Web API バインディング

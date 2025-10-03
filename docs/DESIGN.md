# スネークゲーム 設計方針

## プロジェクト概要

Rustで実装するクラシックなスネークゲーム。
ターミナル上で動作し、シンプルで拡張性の高いアーキテクチャを目指す。

## 基本仕様

- フィールド上でスネークを操作
- 餌を食べると成長
- 壁や自分の体に衝突するとゲームオーバー
- フィールドを全て埋める（スネークの長さ = フィールドのマス数）とゲームクリア
- スコア表示

## アーキテクチャ設計

### モジュール構成

```
src/
├── main.rs              # エントリーポイント
├── game_loop.rs         # ゲームループの実行
├── game_controller.rs   # ゲーム全体の制御
├── game.rs              # ゲーム状態管理
├── snake.rs             # スネークのロジック
├── field.rs             # フィールド管理
├── position.rs          # 座標
├── direction.rs         # 方向
├── food_generator.rs    # 餌の生成
├── collision_detector.rs # 衝突判定
├── input_handler.rs     # キーボード入力処理
└── renderer.rs          # 描画処理
```

### 責務分離

- **main.rs**: エントリーポイント、初期化
- **game_loop.rs**: ゲームループの実行、フレーム制御
- **game_controller.rs**: ゲーム全体の制御、ユースケースの実装
- **game.rs**: ゲーム状態（Start, Playing, GameOver, Paused）、スコア、ハイスコア管理
- **snake.rs**: スネークの位置、方向、移動、成長ロジック
- **field.rs**: フィールドサイズ、境界判定
- **position.rs**: 座標の定義
- **direction.rs**: 方向の定義、逆方向チェック
- **food_generator.rs**: 餌の位置生成（スネークと重ならない位置）
- **collision_detector.rs**: 衝突判定（餌、壁、自己）
- **input_handler.rs**: 非同期入力受付、キーから方向への変換
- **renderer.rs**: ターミナル描画、各画面の描画

## データ構造設計

### Position (座標)
```rust
struct Position {
    x: i32,
    y: i32,
}
```

### Direction (方向)
```rust
enum Direction {
    Up,
    Down,
    Left,
    Right,
}
```

### Snake (スネーク)
```rust
struct Snake {
    body: VecDeque<Position>,  // 頭が先頭
    direction: Direction,
}
```

### Field (フィールド)
```rust
struct Field {
    width: usize,
    height: usize,
}
```

### Game (ゲーム状態)
```rust
struct Game {
    snake: Snake,
    field: Field,
    food: Position,
    score: u32,
    high_score: u32,
    state: GameState,
}

enum GameState {
    Start,      // スタート画面
    Playing,    // ゲームプレイ中
    GameOver,   // ゲームオーバー画面
    GameClear,  // ゲームクリア画面
    Paused,     // 一時停止（オプション）
}
```

## 技術選定

### 依存クレート候補

- **crossterm**: ターミナル操作（クリア、カーソル移動、入力処理）
- **rand**: 餌のランダム生成

### 入出力方針

- **入力**: 非ブロッキングでキー入力を受け付け
- **出力**: フレームごとに画面をクリアして再描画
- **フレームレート**: 約10-15 FPS（調整可能）

## ゲームループ設計

```
1. 入力チェック（方向変更）
2. スネーク移動
3. 衝突判定（餌、壁、自分）
4. 状態更新（スコア、成長）
5. 描画
6. 待機（フレームレート調整）
```

## 拡張性の考慮

- 難易度調整（速度変更）
- スコアランキング
- 複数ステージ
- アイテム追加

## コーディング規約

- エラーハンドリングは`Result`型を活用
- 不変性を優先、可変は必要最小限
- テスト可能な設計（純粋関数を意識）
- ドキュメントコメントを適切に記述

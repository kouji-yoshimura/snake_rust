# 実装TODO

ドメインモデルからボトムアップで実装を進める。

## Phase 1: ドメインモデル層（エンティティと値オブジェクト）

### 1.1 基本的な値オブジェクト
- [ ] `position.rs` - Position構造体の実装
  - [ ] x, y フィールド
  - [ ] new() コンストラクタ
  - [ ] PartialEq, Eq, Copy, Clone の derive
  - [ ] 単体テスト

- [ ] `direction.rs` - Direction列挙型の実装
  - [ ] Up, Down, Left, Right の定義
  - [ ] opposite() メソッド（逆方向を返す）
  - [ ] is_opposite() メソッド
  - [ ] Copy, Clone の derive
  - [ ] 単体テスト

### 1.2 フィールド
- [ ] `field.rs` - Field構造体の実装
  - [ ] width, height フィールド
  - [ ] new() コンストラクタ
  - [ ] is_within_bounds(pos: Position) メソッド
  - [ ] 単体テスト

### 1.3 スネーク
- [ ] `snake.rs` - Snake構造体の実装
  - [ ] body: VecDeque<Position> フィールド
  - [ ] direction: Direction フィールド
  - [ ] new(start_pos: Position, direction: Direction) コンストラクタ
  - [ ] head() メソッド（頭の位置を返す）
  - [ ] move_forward() メソッド（現在の方向に移動）
  - [ ] change_direction(dir: Direction) メソッド
  - [ ] grow() メソッド（体を延長）
  - [ ] contains(pos: Position) メソッド（指定位置が体に含まれるか）
  - [ ] is_colliding_with_self() メソッド
  - [ ] 単体テスト

### 1.4 ゲーム状態
- [ ] `game.rs` - GameState列挙型の実装
  - [ ] Start, Playing, GameOver, Paused の定義
  - [ ] Copy, Clone, PartialEq の derive

- [ ] `game.rs` - Game構造体の実装
  - [ ] snake, field, food, score, high_score, state フィールド
  - [ ] new(width: usize, height: usize) コンストラクタ
  - [ ] reset() メソッド（ゲームリセット）
  - [ ] update_high_score() メソッド
  - [ ] add_score(points: u32) メソッド
  - [ ] set_state(state: GameState) メソッド
  - [ ] 単体テスト

## Phase 2: ドメインサービス層

### 2.1 餌生成サービス
- [ ] `food_generator.rs` - FoodGenerator構造体の実装
  - [ ] new() コンストラクタ
  - [ ] generate(field: &Field, snake: &Snake) メソッド
    - [ ] フィールド内のランダムな位置を生成
    - [ ] スネークの体と重ならない位置を確保
  - [ ] 単体テスト（モック使用）

### 2.2 衝突判定サービス
- [ ] `collision_detector.rs` - CollisionType列挙型の実装
  - [ ] None, Food, Wall, Self の定義

- [ ] `collision_detector.rs` - CollisionDetector構造体の実装
  - [ ] new() コンストラクタ
  - [ ] check_food_collision(snake: &Snake, food: &Position) メソッド
  - [ ] check_wall_collision(snake: &Snake, field: &Field) メソッド
  - [ ] check_self_collision(snake: &Snake) メソッド
  - [ ] check_collision(snake: &Snake, field: &Field, food: &Position) メソッド
  - [ ] 単体テスト

## Phase 3: インフラストラクチャ層

### 3.1 入力処理
- [ ] `Cargo.toml` に crossterm 依存を追加

- [ ] `input_handler.rs` - InputHandler構造体の実装
  - [ ] new() コンストラクタ
  - [ ] poll_key() メソッド（非ブロッキング入力）
  - [ ] key_to_direction(key: KeyEvent) メソッド
  - [ ] 統合テスト（可能な範囲で）

### 3.2 描画処理
- [ ] `renderer.rs` - Renderer構造体の実装
  - [ ] new() コンストラクタ
  - [ ] clear() メソッド
  - [ ] render_start_screen(high_score: u32) メソッド
  - [ ] render_game(game: &Game) メソッド
    - [ ] フィールド枠の描画
    - [ ] スネークの描画
    - [ ] 餌の描画
    - [ ] スコア表示
  - [ ] render_game_over(score: u32, high_score: u32) メソッド
  - [ ] render_paused() メソッド（オプション）
  - [ ] 手動テスト

## Phase 4: アプリケーション層

### 4.1 ゲームコントローラ
- [ ] `game_controller.rs` - GameController構造体の実装
  - [ ] game, food_generator, collision_detector フィールド
  - [ ] new(width: usize, height: usize) コンストラクタ
  - [ ] start() メソッド（UC1: ゲームを開始する）
  - [ ] handle_input(direction: Direction) メソッド（UC2: スネークを操作する）
  - [ ] update() メソッド
    - [ ] スネーク移動
    - [ ] 衝突判定
    - [ ] UC3: 餌を食べる処理
    - [ ] UC4: ゲームオーバー処理
  - [ ] restart() メソッド（UC5: ゲームをリスタートする）
  - [ ] toggle_pause() メソッド（UC6: 一時停止、オプション）
  - [ ] 統合テスト

### 4.2 ゲームループ
- [ ] `game_loop.rs` - GameLoop構造体の実装
  - [ ] game_controller, input_handler, renderer フィールド
  - [ ] new() コンストラクタ
  - [ ] run() メソッド（メインループ）
  - [ ] tick() メソッド（1フレーム処理）
    - [ ] 状態に応じた入力処理
    - [ ] 状態に応じた更新処理
    - [ ] 状態に応じた描画処理
    - [ ] フレームレート制御（sleep）
  - [ ] handle_start_state() メソッド
  - [ ] handle_playing_state() メソッド
  - [ ] handle_game_over_state() メソッド
  - [ ] handle_paused_state() メソッド（オプション）

## Phase 5: エントリーポイント

### 5.1 メイン関数
- [ ] `main.rs` - main関数の実装
  - [ ] ターミナルの初期化（crossterm）
  - [ ] GameLoop の生成
  - [ ] run() の呼び出し
  - [ ] エラーハンドリング
  - [ ] ターミナルのクリーンアップ

## Phase 6: 統合テストと調整

- [ ] エンドツーエンドの動作確認
- [ ] フレームレートの調整
- [ ] UI の微調整（色、レイアウト）
- [ ] バグ修正

## Phase 7: 仕上げ（オプション）

- [ ] README.md の作成
- [ ] 実行方法のドキュメント
- [ ] ゲーム操作説明
- [ ] スクリーンショットの追加
- [ ] リファクタリング
- [ ] パフォーマンス最適化

## 実装の進め方

1. **各Phaseは順番に実装する**（Phase 1 → Phase 2 → ... → Phase 5）
2. **各タスクは完了したらテストを書く**（可能な範囲で）
3. **Phase完了ごとに動作確認を行う**
4. **問題があれば前のPhaseに戻って修正する**

## 依存関係の図

```
Phase 1 (ドメインモデル)
    ↓
Phase 2 (ドメインサービス) - Phase 1 に依存
    ↓
Phase 3 (インフラ) - Phase 1 に依存
    ↓
Phase 4 (アプリケーション) - Phase 1, 2, 3 に依存
    ↓
Phase 5 (エントリーポイント) - Phase 4 に依存
```

# ロバストネス図

## ロバストネス図の記法

- **Actor（アクター）**: 人型アイコン - システムの外部ユーザー
- **Boundary（境界）**: 円 - UIやインターフェース
- **Control（制御）**: 矢印 - ビジネスロジック、制御フロー
- **Entity（エンティティ）**: 円柱 - データモデル、永続化オブジェクト

---

## UC1: ゲームを開始する

```plantuml
@startuml
left to right direction

usecase "ゲームを開始する" as UC1

actor プレイヤー as player
boundary スタート画面 as screen
boundary 入力ハンドラ as input
control ゲームコントローラ as controller
control 餌生成器 as foodgen
entity ゲーム as game
entity スネーク as snake
entity フィールド as field
entity 座標 as food

player --> input
input --> controller
controller --> game
controller --> snake
controller --> field
controller --> foodgen
foodgen --> food
controller --> screen
game --> snake
game --> field
game --> food
@enduml
```

---

## UC2: スネークを操作する

```plantuml
@startuml
left to right direction

usecase "スネークを操作する" as UC2

actor プレイヤー as player
boundary ゲーム画面 as screen
boundary 入力ハンドラ as input
control ゲームコントローラ as controller
entity ゲーム as game
entity スネーク as snake
entity 方向 as direction

player --> input
input --> controller
controller --> snake
controller --> direction
controller --> game
controller --> screen
snake --> direction
@enduml
```

---

## UC3: 餌を食べる

```plantuml
@startuml
left to right direction

usecase "餌を食べる" as UC3

boundary ゲーム画面 as screen
control ゲームコントローラ as controller
control 衝突検出器 as collision
control 餌生成器 as foodgen
entity ゲーム as game
entity スネーク as snake
entity 座標 as food
entity フィールド as field

controller --> snake
controller --> collision
controller --> game
controller --> foodgen
controller --> screen
collision --> snake
collision --> food
foodgen --> field
foodgen --> food
game --> snake
game --> food
snake --> food
@enduml
```

---

## UC4: ゲームオーバーになる

```plantuml
@startuml
left to right direction

usecase "ゲームオーバーになる" as UC4

boundary ゲーム画面 as screen
boundary ゲームオーバー画面 as gameover
control ゲームコントローラ as controller
control 衝突検出器 as collision
entity ゲーム as game
entity スネーク as snake
entity フィールド as field

controller --> snake
controller --> collision
controller --> game
controller --> gameover
collision --> snake
collision --> field
game --> snake
game --> field
@enduml
```

---

## UC5: ゲームをリスタートする

```plantuml
@startuml
left to right direction

usecase "ゲームをリスタートする" as UC5

actor プレイヤー as player
boundary ゲームオーバー画面 as gameover
boundary 入力ハンドラ as input
control ゲームコントローラ as controller
control 餌生成器 as foodgen
entity ゲーム as game
entity スネーク as snake
entity フィールド as field
entity 座標 as food

player --> input
input --> controller
controller --> game
controller --> snake
controller --> foodgen
controller --> gameover
foodgen --> field
foodgen --> food
game --> snake
game --> food
@enduml
```

---

## メインゲームループ

```plantuml
@startuml
left to right direction

usecase "メインゲームループ" as Loop

boundary ゲーム画面 as screen
boundary 入力ハンドラ as input
control ゲームループ as loop
control ゲームコントローラ as controller
control 衝突検出器 as collision
control レンダラー as renderer
entity ゲーム as game
entity スネーク as snake
entity 座標 as food
entity フィールド as field

loop --> input
loop --> controller
loop --> renderer
loop --> game
controller --> snake
controller --> collision
controller --> game
controller --> renderer
collision --> snake
collision --> food
collision --> field
renderer --> screen
renderer --> game
game --> snake
game --> food
game --> field
@enduml
```

---

## 各レイヤーの責務

### Boundary（境界オブジェクト）
- **Start Screen**: スタート画面のUI表示
- **Game Screen**: ゲームプレイ画面のUI表示
- **Game Over Screen**: ゲームオーバー画面のUI表示
- **Input Handler**: キーボード入力の受付と変換

### Control（制御オブジェクト）
- **Game Controller**: ゲーム全体の制御とオーケストレーション
- **Game Loop**: メインループの実行と制御
- **Collision Detector**: 衝突判定ロジック
- **Food Generator**: 餌の生成ロジック
- **Renderer**: 描画処理の制御

### Entity（エンティティオブジェクト）
- **Game**: ゲーム状態の保持
- **Snake**: スネークのデータと状態
- **Field**: フィールド情報
- **Position**: 座標データ
- **Direction**: 方向データ

## ロバストネス分析のポイント

### 1. 境界とエンティティの直接通信の排除
- アクターは境界を通じてのみシステムとやり取りする
- 境界とエンティティの間には必ず制御オブジェクトを配置

### 2. 制御オブジェクトの適切な配置
- **Game Controller**: 複数のユースケースで共有される中心的な制御
- **Collision Detector**: 衝突判定の複雑なロジックを分離
- **Food Generator**: 餌生成の特定ロジックを分離

### 3. エンティティの独立性
- エンティティは他のエンティティや制御オブジェクトに依存しない
- 純粋なデータと基本操作のみを持つ

### 4. ユースケース間の共通パターン
- 入力処理 → 制御 → エンティティ更新 → 描画
- このパターンがゲームループで繰り返される

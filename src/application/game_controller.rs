use crate::domain::{
    CollisionDetector, CollisionType, Direction, FoodGenerator, Game, GameState,
};

/// ゲーム全体の制御を担当するコントローラ
pub struct GameController {
    game: Game,
    food_generator: FoodGenerator,
    collision_detector: CollisionDetector,
}

impl GameController {
    /// 新しいゲームコントローラを生成する
    pub fn new(width: usize, height: usize) -> Self {
        let mut game = Game::new(width, height);
        let mut food_generator = FoodGenerator::new();
        let collision_detector = CollisionDetector::new();

        // 初期の餌を生成
        let food = food_generator.generate(game.field(), game.snake());
        game.set_food(food);

        Self {
            game,
            food_generator,
            collision_detector,
        }
    }

    /// ゲームを開始する（Start → Playing）
    pub fn start(&mut self) {
        self.game.set_state(GameState::Playing);
    }

    /// 入力を処理して方向を変更する
    pub fn handle_input(&mut self, direction: Direction) {
        // 逆方向でなければ方向を変更
        if !self.game.snake().direction().is_opposite(&direction) {
            self.game.snake_mut().change_direction(direction);
        }
    }

    /// ゲーム状態を1フレーム更新する
    pub fn update(&mut self) {
        if self.game.state() != GameState::Playing {
            return;
        }

        // スネークを移動
        self.game.snake_mut().move_forward();

        // 衝突判定
        let collision = self.collision_detector.check_collision(
            self.game.snake(),
            self.game.field(),
            &self.game.food(),
        );

        match collision {
            CollisionType::Food => {
                // 餌を食べた
                self.game.add_score(10);
                self.game.snake_mut().grow();

                // ゲームクリア判定
                if self.game.is_game_clear() {
                    self.game.set_state(GameState::GameClear);
                    self.game.update_high_score();
                } else {
                    // 新しい餌を生成
                    let new_food = self
                        .food_generator
                        .generate(self.game.field(), self.game.snake());
                    self.game.set_food(new_food);
                }
            }
            CollisionType::Wall | CollisionType::SelfCollision => {
                // ゲームオーバー
                self.game.set_state(GameState::GameOver);
                self.game.update_high_score();
            }
            CollisionType::None => {
                // 何もしない
            }
        }
    }

    /// ゲームをリスタートする
    pub fn restart(&mut self) {
        self.game.reset();

        // 新しい餌を生成
        let food = self
            .food_generator
            .generate(self.game.field(), self.game.snake());
        self.game.set_food(food);
    }

    /// 一時停止のトグル
    pub fn toggle_pause(&mut self) {
        match self.game.state() {
            GameState::Playing => {
                self.game.set_state(GameState::Paused);
            }
            GameState::Paused => {
                self.game.set_state(GameState::Playing);
            }
            _ => {}
        }
    }

    /// ゲームの参照を取得
    pub fn game(&self) -> &Game {
        &self.game
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::Position;

    #[test]
    fn test_new_game_controller() {
        let controller = GameController::new(10, 10);
        assert_eq!(controller.game().state(), GameState::Start);
        assert_eq!(controller.game().score(), 0);
    }

    #[test]
    fn test_start() {
        let mut controller = GameController::new(10, 10);
        controller.start();
        assert_eq!(controller.game().state(), GameState::Playing);
    }

    #[test]
    fn test_handle_input() {
        let mut controller = GameController::new(10, 10);
        controller.start();

        let initial_direction = controller.game().snake().direction();
        controller.handle_input(Direction::Down);

        // 方向が変わる（Rightの逆方向はLeftなので、Downは有効）
        assert_eq!(controller.game().snake().direction(), Direction::Down);

        // 逆方向は無視される
        controller.handle_input(Direction::Up);
        assert_eq!(controller.game().snake().direction(), Direction::Down);
    }

    #[test]
    fn test_update_moves_snake() {
        let mut controller = GameController::new(10, 10);
        controller.start();

        let initial_head = controller.game().snake().head();
        controller.update();

        // スネークが移動している
        assert_ne!(controller.game().snake().head(), initial_head);
    }

    #[test]
    fn test_restart() {
        let mut controller = GameController::new(10, 10);
        controller.start();
        controller.game.add_score(100);
        controller.game.update_high_score();

        controller.restart();

        assert_eq!(controller.game().score(), 0);
        assert_eq!(controller.game().high_score(), 100);
        assert_eq!(controller.game().state(), GameState::Playing);
    }

    #[test]
    fn test_toggle_pause() {
        let mut controller = GameController::new(10, 10);
        controller.start();

        assert_eq!(controller.game().state(), GameState::Playing);

        controller.toggle_pause();
        assert_eq!(controller.game().state(), GameState::Paused);

        controller.toggle_pause();
        assert_eq!(controller.game().state(), GameState::Playing);
    }

    #[test]
    fn test_game_over_on_wall_collision() {
        let mut controller = GameController::new(10, 10);
        controller.start();

        // 壁に向かって移動させる
        controller.handle_input(Direction::Left);
        for _ in 0..20 {
            controller.update();
            if controller.game().state() == GameState::GameOver {
                break;
            }
        }

        assert_eq!(controller.game().state(), GameState::GameOver);
    }
}

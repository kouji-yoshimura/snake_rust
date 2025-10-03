use crate::domain::value_object::{Direction, Position};
use crate::domain::entity::{Field, Snake};

/// ゲームの状態を表す列挙型
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GameState {
    Start,
    Playing,
    GameOver,
    GameClear,
    Paused,
}

/// ゲーム全体の状態を管理する構造体
#[derive(Debug, Clone)]
pub struct Game {
    snake: Snake,
    field: Field,
    food: Position,
    score: u32,
    high_score: u32,
    state: GameState,
}

impl Game {
    /// 新しいゲームを生成する
    pub fn new(width: usize, height: usize) -> Self {
        let field = Field::new(width, height);
        let start_pos = Position::new((width / 2) as i32, (height / 2) as i32);
        let snake = Snake::new(start_pos, Direction::Right);
        let food = Position::new((width / 4) as i32, (height / 4) as i32);

        Self {
            snake,
            field,
            food,
            score: 0,
            high_score: 0,
            state: GameState::Start,
        }
    }

    /// ゲームをリセットする（スコアとハイスコアは保持）
    pub fn reset(&mut self) {
        let width = self.field.width;
        let height = self.field.height;
        let start_pos = Position::new((width / 2) as i32, (height / 2) as i32);

        self.snake = Snake::new(start_pos, Direction::Right);
        self.food = Position::new((width / 4) as i32, (height / 4) as i32);
        self.score = 0;
        self.state = GameState::Playing;
    }

    /// ハイスコアを更新する
    pub fn update_high_score(&mut self) {
        if self.score > self.high_score {
            self.high_score = self.score;
        }
    }

    /// スコアを加算する
    pub fn add_score(&mut self, points: u32) {
        self.score += points;
    }

    /// ゲーム状態を設定する
    pub fn set_state(&mut self, state: GameState) {
        self.state = state;
    }

    /// 餌の位置を設定する
    pub fn set_food(&mut self, food: Position) {
        self.food = food;
    }

    /// ゲームクリア条件を満たしているか判定する
    /// （スネークの長さがフィールドのマス数と等しい）
    pub fn is_game_clear(&self) -> bool {
        let field_size = self.field.width * self.field.height;
        self.snake.len() == field_size
    }

    // Getter メソッド

    pub fn snake(&self) -> &Snake {
        &self.snake
    }

    pub fn snake_mut(&mut self) -> &mut Snake {
        &mut self.snake
    }

    pub fn field(&self) -> &Field {
        &self.field
    }

    pub fn food(&self) -> Position {
        self.food
    }

    pub fn score(&self) -> u32 {
        self.score
    }

    pub fn high_score(&self) -> u32 {
        self.high_score
    }

    pub fn state(&self) -> GameState {
        self.state
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_new_game() {
        let game = Game::new(30, 15);
        assert_eq!(game.score(), 0);
        assert_eq!(game.high_score(), 0);
        assert_eq!(game.state(), GameState::Start);
        assert_eq!(game.field().width, 30);
        assert_eq!(game.field().height, 15);
    }

    #[test]
    fn test_reset() {
        let mut game = Game::new(30, 15);
        game.add_score(100);
        game.update_high_score();
        game.set_state(GameState::GameOver);

        game.reset();

        assert_eq!(game.score(), 0);
        assert_eq!(game.high_score(), 100); // ハイスコアは保持
        assert_eq!(game.state(), GameState::Playing);
    }

    #[test]
    fn test_update_high_score() {
        let mut game = Game::new(30, 15);

        game.add_score(50);
        game.update_high_score();
        assert_eq!(game.high_score(), 50);

        game.add_score(30);
        game.update_high_score();
        assert_eq!(game.high_score(), 80);

        // スコアをリセット
        game.reset();
        assert_eq!(game.score(), 0);
        assert_eq!(game.high_score(), 80); // ハイスコアは保持
    }

    #[test]
    fn test_add_score() {
        let mut game = Game::new(30, 15);
        assert_eq!(game.score(), 0);

        game.add_score(10);
        assert_eq!(game.score(), 10);

        game.add_score(20);
        assert_eq!(game.score(), 30);
    }

    #[test]
    fn test_set_state() {
        let mut game = Game::new(30, 15);
        assert_eq!(game.state(), GameState::Start);

        game.set_state(GameState::Playing);
        assert_eq!(game.state(), GameState::Playing);

        game.set_state(GameState::Paused);
        assert_eq!(game.state(), GameState::Paused);

        game.set_state(GameState::GameOver);
        assert_eq!(game.state(), GameState::GameOver);
    }

    #[test]
    fn test_set_food() {
        let mut game = Game::new(30, 15);
        let new_food = Position::new(10, 10);

        game.set_food(new_food);
        assert_eq!(game.food(), new_food);
    }

    #[test]
    fn test_game_state_equality() {
        assert_eq!(GameState::Start, GameState::Start);
        assert_ne!(GameState::Start, GameState::Playing);
        assert_ne!(GameState::Playing, GameState::GameOver);
        assert_ne!(GameState::GameOver, GameState::GameClear);
    }

    #[test]
    fn test_is_game_clear() {
        let mut game = Game::new(3, 3); // 3x3 = 9マス
        assert!(!game.is_game_clear());

        // スネークを8マス分成長させる（初期1マス + 8マス = 9マス）
        for _ in 0..8 {
            game.snake_mut().grow();
        }

        assert!(game.is_game_clear());
    }

    #[test]
    fn test_is_not_game_clear() {
        let mut game = Game::new(10, 10); // 10x10 = 100マス
        assert!(!game.is_game_clear());

        // スネークを50マス分成長させても、まだクリアではない
        for _ in 0..49 {
            game.snake_mut().grow();
        }

        assert!(!game.is_game_clear());
    }
}

use crate::domain::value_object::Position;
use crate::domain::entity::{Field, Snake};

/// 衝突のタイプを表す列挙型
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CollisionType {
    None,
    Food,
    Wall,
    SelfCollision,
}

/// 衝突判定を行うサービス
pub struct CollisionDetector;

impl CollisionDetector {
    pub fn new() -> Self {
        Self
    }

    /// 餌との衝突を判定
    pub fn check_food_collision(&self, snake: &Snake, food: &Position) -> bool {
        snake.head() == *food
    }

    /// 壁との衝突を判定
    pub fn check_wall_collision(&self, snake: &Snake, field: &Field) -> bool {
        !field.is_within_bounds(&snake.head())
    }

    /// 自己衝突を判定
    pub fn check_self_collision(&self, snake: &Snake) -> bool {
        snake.is_colliding_with_self()
    }

    /// 全ての衝突を判定し、優先度の高い衝突タイプを返す
    /// 優先度: Wall > SelfCollision > Food > None
    pub fn check_collision(&self, snake: &Snake, field: &Field, food: &Position) -> CollisionType {
        if self.check_wall_collision(snake, field) {
            return CollisionType::Wall;
        }

        if self.check_self_collision(snake) {
            return CollisionType::SelfCollision;
        }

        if self.check_food_collision(snake, food) {
            return CollisionType::Food;
        }

        CollisionType::None
    }
}

impl Default for CollisionDetector {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::value_object::Direction;

    #[test]
    fn test_check_food_collision() {
        let detector = CollisionDetector::new();
        let snake = Snake::new(Position::new(5, 5), Direction::Right);
        let food = Position::new(5, 5);

        assert!(detector.check_food_collision(&snake, &food));

        let food2 = Position::new(6, 5);
        assert!(!detector.check_food_collision(&snake, &food2));
    }

    #[test]
    fn test_check_wall_collision() {
        let detector = CollisionDetector::new();
        let field = Field::new(10, 10);

        // フィールド内
        let snake = Snake::new(Position::new(5, 5), Direction::Right);
        assert!(!detector.check_wall_collision(&snake, &field));

        // フィールド外（左）
        let snake = Snake::new(Position::new(-1, 5), Direction::Left);
        assert!(detector.check_wall_collision(&snake, &field));

        // フィールド外（上）
        let snake = Snake::new(Position::new(5, -1), Direction::Up);
        assert!(detector.check_wall_collision(&snake, &field));

        // フィールド外（右）
        let snake = Snake::new(Position::new(10, 5), Direction::Right);
        assert!(detector.check_wall_collision(&snake, &field));

        // フィールド外（下）
        let snake = Snake::new(Position::new(5, 10), Direction::Down);
        assert!(detector.check_wall_collision(&snake, &field));
    }

    #[test]
    fn test_check_self_collision() {
        let detector = CollisionDetector::new();
        let mut snake = Snake::new(Position::new(5, 5), Direction::Right);

        // 長さ1では自己衝突しない
        assert!(!detector.check_self_collision(&snake));

        // スネークを長くする
        snake.grow(); // (6, 5)
        snake.grow(); // (7, 5)
        snake.change_direction(Direction::Down);
        snake.grow(); // (7, 6)
        snake.change_direction(Direction::Left);
        snake.grow(); // (6, 6)

        assert!(!detector.check_self_collision(&snake));

        // 自己衝突させる
        snake.change_direction(Direction::Up);
        snake.grow(); // (6, 5) - 既に体に含まれている
        assert!(detector.check_self_collision(&snake));
    }

    #[test]
    fn test_check_collision() {
        let detector = CollisionDetector::new();
        let field = Field::new(10, 10);
        let food = Position::new(8, 5);

        // 衝突なし
        let snake = Snake::new(Position::new(5, 5), Direction::Right);
        assert_eq!(
            detector.check_collision(&snake, &field, &food),
            CollisionType::None
        );

        // 餌との衝突
        let snake = Snake::new(Position::new(8, 5), Direction::Right);
        assert_eq!(
            detector.check_collision(&snake, &field, &food),
            CollisionType::Food
        );

        // 壁との衝突
        let snake = Snake::new(Position::new(-1, 5), Direction::Left);
        assert_eq!(
            detector.check_collision(&snake, &field, &food),
            CollisionType::Wall
        );

        // 自己衝突
        let mut snake = Snake::new(Position::new(5, 5), Direction::Right);
        snake.grow();
        snake.grow();
        snake.change_direction(Direction::Down);
        snake.grow();
        snake.change_direction(Direction::Left);
        snake.grow();
        snake.change_direction(Direction::Up);
        snake.grow(); // 自己衝突
        assert_eq!(
            detector.check_collision(&snake, &field, &food),
            CollisionType::SelfCollision
        );
    }
}

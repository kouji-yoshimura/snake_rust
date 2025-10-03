use crate::domain::value_object::Position;
use crate::domain::entity::{Field, Snake};
use rand::Rng;

/// 餌の生成を行うサービス
pub struct FoodGenerator {
    rng: rand::rngs::ThreadRng,
}

impl FoodGenerator {
    pub fn new() -> Self {
        Self {
            rng: rand::thread_rng(),
        }
    }

    /// スネークと重ならない位置に餌を生成する
    /// 最大試行回数を設定し、見つからない場合はフィールドの最初の空き位置を返す
    pub fn generate(&mut self, field: &Field, snake: &Snake) -> Position {
        const MAX_ATTEMPTS: usize = 100;

        for _ in 0..MAX_ATTEMPTS {
            let x = self.rng.gen_range(0..field.width as i32);
            let y = self.rng.gen_range(0..field.height as i32);
            let pos = Position::new(x, y);

            if !snake.contains(&pos) {
                return pos;
            }
        }

        // 最大試行回数を超えた場合、全探索で空き位置を探す
        for y in 0..field.height as i32 {
            for x in 0..field.width as i32 {
                let pos = Position::new(x, y);
                if !snake.contains(&pos) {
                    return pos;
                }
            }
        }

        // フィールドが完全に埋まっている場合（ゲームクリア状態）
        // とりあえず(0, 0)を返す（実際にはこの状態にならないはず）
        Position::new(0, 0)
    }
}

impl Default for FoodGenerator {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::value_object::Direction;

    #[test]
    fn test_generate_food() {
        let mut generator = FoodGenerator::new();
        let field = Field::new(10, 10);
        let snake = Snake::new(Position::new(5, 5), Direction::Right);

        let food = generator.generate(&field, &snake);

        // フィールド内の位置である
        assert!(field.is_within_bounds(&food));

        // スネークと重ならない
        assert!(!snake.contains(&food));
    }

    #[test]
    fn test_generate_food_multiple_times() {
        let mut generator = FoodGenerator::new();
        let field = Field::new(10, 10);
        let snake = Snake::new(Position::new(5, 5), Direction::Right);

        // 複数回生成して、すべて有効な位置であることを確認
        for _ in 0..20 {
            let food = generator.generate(&field, &snake);
            assert!(field.is_within_bounds(&food));
            assert!(!snake.contains(&food));
        }
    }

    #[test]
    fn test_generate_food_with_long_snake() {
        let mut generator = FoodGenerator::new();
        let field = Field::new(10, 10);
        let mut snake = Snake::new(Position::new(5, 5), Direction::Right);

        // スネークを長くする
        for _ in 0..20 {
            snake.grow();
        }

        let food = generator.generate(&field, &snake);

        // フィールド内の位置である
        assert!(field.is_within_bounds(&food));

        // スネークと重ならない
        assert!(!snake.contains(&food));
    }

    #[test]
    fn test_generate_food_deterministic_fallback() {
        let mut generator = FoodGenerator::new();
        let field = Field::new(3, 3);

        // フィールドをほぼ埋める
        let mut snake = Snake::new(Position::new(0, 0), Direction::Right);
        for _ in 0..7 {
            snake.grow(); // 8マス埋める（9マス中）
        }

        let food = generator.generate(&field, &snake);

        // 有効な位置が生成される
        assert!(field.is_within_bounds(&food));
        assert!(!snake.contains(&food));
    }
}

use crate::domain::value_object::{Direction, Position};
use std::collections::VecDeque;

/// スネークを表す構造体
#[derive(Debug, Clone)]
pub struct Snake {
    /// スネークの体（頭が先頭）
    body: VecDeque<Position>,
    /// 現在の移動方向
    direction: Direction,
}

impl Snake {
    /// 新しいスネークを生成する
    pub fn new(start_pos: Position, direction: Direction) -> Self {
        let mut body = VecDeque::new();
        body.push_back(start_pos);
        Self { body, direction }
    }

    /// スネークの頭の位置を取得
    pub fn head(&self) -> Position {
        *self.body.front().expect("Snake must have at least one segment")
    }

    /// 現在の方向を取得
    pub fn direction(&self) -> Direction {
        self.direction
    }

    /// 移動方向を変更する
    pub fn change_direction(&mut self, new_direction: Direction) {
        self.direction = new_direction;
    }

    /// 現在の方向に1マス移動する
    pub fn move_forward(&mut self) {
        let current_head = self.head();
        let new_head = match self.direction {
            Direction::Up => Position::new(current_head.x, current_head.y - 1),
            Direction::Down => Position::new(current_head.x, current_head.y + 1),
            Direction::Left => Position::new(current_head.x - 1, current_head.y),
            Direction::Right => Position::new(current_head.x + 1, current_head.y),
        };

        self.body.push_front(new_head);
        self.body.pop_back();
    }

    /// スネークを成長させる（尾を削除しない）
    pub fn grow(&mut self) {
        let current_head = self.head();
        let new_head = match self.direction {
            Direction::Up => Position::new(current_head.x, current_head.y - 1),
            Direction::Down => Position::new(current_head.x, current_head.y + 1),
            Direction::Left => Position::new(current_head.x - 1, current_head.y),
            Direction::Right => Position::new(current_head.x + 1, current_head.y),
        };

        self.body.push_front(new_head);
    }

    /// 指定された位置がスネークの体に含まれるかを判定
    pub fn contains(&self, pos: &Position) -> bool {
        self.body.contains(pos)
    }

    /// 自己衝突しているかを判定（頭が体の他の部分と重なっているか）
    pub fn is_colliding_with_self(&self) -> bool {
        let head = self.head();
        self.body.iter().skip(1).any(|segment| *segment == head)
    }

    /// スネークの体全体を取得（イテレータ）
    pub fn body(&self) -> impl Iterator<Item = &Position> {
        self.body.iter()
    }

    /// スネークの体の長さを取得
    pub fn len(&self) -> usize {
        self.body.len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_new_snake() {
        let snake = Snake::new(Position::new(5, 5), Direction::Right);
        assert_eq!(snake.head(), Position::new(5, 5));
        assert_eq!(snake.direction(), Direction::Right);
        assert_eq!(snake.len(), 1);
    }

    #[test]
    fn test_move_forward() {
        let mut snake = Snake::new(Position::new(5, 5), Direction::Right);
        snake.move_forward();
        assert_eq!(snake.head(), Position::new(6, 5));

        snake.change_direction(Direction::Down);
        snake.move_forward();
        assert_eq!(snake.head(), Position::new(6, 6));
    }

    #[test]
    fn test_grow() {
        let mut snake = Snake::new(Position::new(5, 5), Direction::Right);
        assert_eq!(snake.len(), 1);

        snake.grow();
        assert_eq!(snake.len(), 2);
        assert_eq!(snake.head(), Position::new(6, 5));

        snake.grow();
        assert_eq!(snake.len(), 3);
        assert_eq!(snake.head(), Position::new(7, 5));
    }

    #[test]
    fn test_contains() {
        let mut snake = Snake::new(Position::new(5, 5), Direction::Right);
        snake.grow(); // (6, 5)
        snake.grow(); // (7, 5)

        assert!(snake.contains(&Position::new(5, 5)));
        assert!(snake.contains(&Position::new(6, 5)));
        assert!(snake.contains(&Position::new(7, 5)));
        assert!(!snake.contains(&Position::new(8, 5)));
        assert!(!snake.contains(&Position::new(5, 6)));
    }

    #[test]
    fn test_is_colliding_with_self() {
        let mut snake = Snake::new(Position::new(5, 5), Direction::Right);

        // 長さ1では自己衝突しない
        assert!(!snake.is_colliding_with_self());

        // 長さを増やす
        snake.grow(); // (6, 5)
        snake.grow(); // (7, 5)
        snake.change_direction(Direction::Down);
        snake.grow(); // (7, 6)
        snake.change_direction(Direction::Left);
        snake.grow(); // (6, 6)

        // まだ自己衝突していない
        assert!(!snake.is_colliding_with_self());

        // 上に移動して自己衝突
        snake.change_direction(Direction::Up);
        snake.grow(); // (6, 5) - これは既に体に含まれている
        assert!(snake.is_colliding_with_self());
    }

    #[test]
    fn test_change_direction() {
        let mut snake = Snake::new(Position::new(5, 5), Direction::Right);
        assert_eq!(snake.direction(), Direction::Right);

        snake.change_direction(Direction::Down);
        assert_eq!(snake.direction(), Direction::Down);

        snake.change_direction(Direction::Left);
        assert_eq!(snake.direction(), Direction::Left);
    }

    #[test]
    fn test_body_iterator() {
        let mut snake = Snake::new(Position::new(5, 5), Direction::Right);
        snake.grow();
        snake.grow();

        let positions: Vec<Position> = snake.body().copied().collect();
        assert_eq!(positions.len(), 3);
        assert_eq!(positions[0], Position::new(7, 5)); // head
    }
}

/// 2次元座標を表す値オブジェクト
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Position {
    pub x: i32,
    pub y: i32,
}

impl Position {
    /// 新しい座標を生成する
    pub fn new(x: i32, y: i32) -> Self {
        Self { x, y }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_new_position() {
        let pos = Position::new(5, 10);
        assert_eq!(pos.x, 5);
        assert_eq!(pos.y, 10);
    }

    #[test]
    fn test_position_equality() {
        let pos1 = Position::new(3, 4);
        let pos2 = Position::new(3, 4);
        let pos3 = Position::new(3, 5);

        assert_eq!(pos1, pos2);
        assert_ne!(pos1, pos3);
    }

    #[test]
    fn test_position_copy() {
        let pos1 = Position::new(1, 2);
        let pos2 = pos1; // Copy trait によりコピーされる
        assert_eq!(pos1, pos2);
    }
}

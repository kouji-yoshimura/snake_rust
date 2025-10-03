use crate::domain::value_object::Position;

/// ゲームフィールドを表す構造体
#[derive(Debug, Clone)]
pub struct Field {
    pub width: usize,
    pub height: usize,
}

impl Field {
    /// 新しいフィールドを生成する
    pub fn new(width: usize, height: usize) -> Self {
        Self { width, height }
    }

    /// 指定された座標がフィールド内かどうかを判定
    pub fn is_within_bounds(&self, pos: &Position) -> bool {
        pos.x >= 0
            && pos.y >= 0
            && pos.x < self.width as i32
            && pos.y < self.height as i32
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_new_field() {
        let field = Field::new(30, 15);
        assert_eq!(field.width, 30);
        assert_eq!(field.height, 15);
    }

    #[test]
    fn test_is_within_bounds() {
        let field = Field::new(10, 10);

        // フィールド内
        assert!(field.is_within_bounds(&Position::new(0, 0)));
        assert!(field.is_within_bounds(&Position::new(5, 5)));
        assert!(field.is_within_bounds(&Position::new(9, 9)));

        // フィールド外
        assert!(!field.is_within_bounds(&Position::new(-1, 0)));
        assert!(!field.is_within_bounds(&Position::new(0, -1)));
        assert!(!field.is_within_bounds(&Position::new(10, 5)));
        assert!(!field.is_within_bounds(&Position::new(5, 10)));
        assert!(!field.is_within_bounds(&Position::new(10, 10)));
    }

    #[test]
    fn test_boundary_conditions() {
        let field = Field::new(20, 15);

        // 境界線上
        assert!(field.is_within_bounds(&Position::new(0, 0)));
        assert!(field.is_within_bounds(&Position::new(19, 0)));
        assert!(field.is_within_bounds(&Position::new(0, 14)));
        assert!(field.is_within_bounds(&Position::new(19, 14)));

        // 境界線外
        assert!(!field.is_within_bounds(&Position::new(20, 0)));
        assert!(!field.is_within_bounds(&Position::new(0, 15)));
    }
}

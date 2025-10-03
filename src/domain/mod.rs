pub mod value_object;
pub mod entity;
pub mod service;

// 再エクスポートで使いやすくする
pub use value_object::{Position, Direction};
pub use entity::{Field, Snake, Game, GameState};
pub use service::{FoodGenerator, CollisionDetector, CollisionType};

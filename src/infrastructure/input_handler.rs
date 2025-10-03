use crate::domain::value_object::Direction;
use crossterm::event::{self, Event, KeyCode, KeyEvent};
use std::time::Duration;

/// キーボード入力を処理するハンドラ
pub struct InputHandler;

impl InputHandler {
    pub fn new() -> Self {
        Self
    }

    /// 非ブロッキングでキー入力をポーリングする
    /// タイムアウトは短く設定してゲームループを妨げないようにする
    pub fn poll_key(&self) -> Option<KeyEvent> {
        if event::poll(Duration::from_millis(1)).ok()? {
            if let Event::Key(key_event) = event::read().ok()? {
                return Some(key_event);
            }
        }
        None
    }

    /// キーイベントを方向に変換する
    pub fn key_to_direction(&self, key: KeyEvent) -> Option<Direction> {
        match key.code {
            KeyCode::Up => Some(Direction::Up),
            KeyCode::Down => Some(Direction::Down),
            KeyCode::Left => Some(Direction::Left),
            KeyCode::Right => Some(Direction::Right),
            _ => None,
        }
    }

    /// 特定のキーコードを検出する
    pub fn is_key(&self, key: KeyEvent, code: KeyCode) -> bool {
        key.code == code
    }

    /// Qキー（終了）の検出
    pub fn is_quit_key(&self, key: KeyEvent) -> bool {
        matches!(key.code, KeyCode::Char('q') | KeyCode::Char('Q'))
    }

    /// Rキー（リスタート）の検出
    pub fn is_restart_key(&self, key: KeyEvent) -> bool {
        matches!(key.code, KeyCode::Char('r') | KeyCode::Char('R'))
    }

    /// Pキー（一時停止）の検出
    pub fn is_pause_key(&self, key: KeyEvent) -> bool {
        matches!(key.code, KeyCode::Char('p') | KeyCode::Char('P'))
    }
}

impl Default for InputHandler {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_key_to_direction() {
        let handler = InputHandler::new();

        let up_key = KeyEvent::from(KeyCode::Up);
        assert_eq!(handler.key_to_direction(up_key), Some(Direction::Up));

        let down_key = KeyEvent::from(KeyCode::Down);
        assert_eq!(handler.key_to_direction(down_key), Some(Direction::Down));

        let left_key = KeyEvent::from(KeyCode::Left);
        assert_eq!(handler.key_to_direction(left_key), Some(Direction::Left));

        let right_key = KeyEvent::from(KeyCode::Right);
        assert_eq!(handler.key_to_direction(right_key), Some(Direction::Right));

        let other_key = KeyEvent::from(KeyCode::Char('a'));
        assert_eq!(handler.key_to_direction(other_key), None);
    }

    #[test]
    fn test_is_quit_key() {
        let handler = InputHandler::new();

        let q_key = KeyEvent::from(KeyCode::Char('q'));
        assert!(handler.is_quit_key(q_key));

        let q_upper_key = KeyEvent::from(KeyCode::Char('Q'));
        assert!(handler.is_quit_key(q_upper_key));

        let other_key = KeyEvent::from(KeyCode::Char('a'));
        assert!(!handler.is_quit_key(other_key));
    }

    #[test]
    fn test_is_restart_key() {
        let handler = InputHandler::new();

        let r_key = KeyEvent::from(KeyCode::Char('r'));
        assert!(handler.is_restart_key(r_key));

        let r_upper_key = KeyEvent::from(KeyCode::Char('R'));
        assert!(handler.is_restart_key(r_upper_key));

        let other_key = KeyEvent::from(KeyCode::Char('a'));
        assert!(!handler.is_restart_key(other_key));
    }

    #[test]
    fn test_is_pause_key() {
        let handler = InputHandler::new();

        let p_key = KeyEvent::from(KeyCode::Char('p'));
        assert!(handler.is_pause_key(p_key));

        let p_upper_key = KeyEvent::from(KeyCode::Char('P'));
        assert!(handler.is_pause_key(p_upper_key));

        let other_key = KeyEvent::from(KeyCode::Char('a'));
        assert!(!handler.is_pause_key(other_key));
    }
}

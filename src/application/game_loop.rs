use crate::application::GameController;
use crate::domain::GameState;
use crate::infrastructure::{InputHandler, Renderer};
use std::io;
use std::thread;
use std::time::Duration;

/// ゲームのメインループを実行する
pub struct GameLoop {
    controller: GameController,
    input_handler: InputHandler,
    renderer: Renderer,
    frame_duration: Duration,
}

impl GameLoop {
    /// 新しいゲームループを生成する
    pub fn new(width: usize, height: usize, fps: u32) -> io::Result<Self> {
        let controller = GameController::new(width, height);
        let input_handler = InputHandler::new();
        let renderer = Renderer::new()?;
        let frame_duration = Duration::from_millis(1000 / fps as u64);

        Ok(Self {
            controller,
            input_handler,
            renderer,
            frame_duration,
        })
    }

    /// ゲームループを実行する
    pub fn run(&mut self) -> io::Result<()> {
        loop {
            if !self.tick()? {
                break;
            }
            thread::sleep(self.frame_duration);
        }
        Ok(())
    }

    /// 1フレーム分の処理を実行する
    /// 戻り値: ゲームを続行する場合はtrue、終了する場合はfalse
    fn tick(&mut self) -> io::Result<bool> {
        // 入力処理
        if let Some(key) = self.input_handler.poll_key() {
            // 終了キー
            if self.input_handler.is_quit_key(key) {
                return Ok(false);
            }

            // 状態に応じた入力処理
            match self.controller.game().state() {
                GameState::Start => {
                    // 任意のキーでゲーム開始
                    self.controller.start();
                }
                GameState::Playing => {
                    self.handle_playing_input(key);
                }
                GameState::GameOver | GameState::GameClear => {
                    self.handle_game_end_input(key);
                }
                GameState::Paused => {
                    self.handle_paused_input(key);
                }
            }
        }

        // 更新処理
        if self.controller.game().state() == GameState::Playing {
            self.controller.update();
        }

        // 描画処理
        self.render()?;

        Ok(true)
    }

    /// Playing状態での入力処理
    fn handle_playing_input(&mut self, key: crossterm::event::KeyEvent) {
        // 方向キー
        if let Some(direction) = self.input_handler.key_to_direction(key) {
            self.controller.handle_input(direction);
        }

        // 一時停止キー
        if self.input_handler.is_pause_key(key) {
            self.controller.toggle_pause();
        }
    }

    /// ゲーム終了状態（GameOver/GameClear）での入力処理
    fn handle_game_end_input(&mut self, key: crossterm::event::KeyEvent) {
        // リスタートキー
        if self.input_handler.is_restart_key(key) {
            self.controller.restart();
        }
    }

    /// Paused状態での入力処理
    fn handle_paused_input(&mut self, key: crossterm::event::KeyEvent) {
        // 一時停止解除キー
        if self.input_handler.is_pause_key(key) {
            self.controller.toggle_pause();
        }
    }

    /// 状態に応じた描画を行う
    fn render(&mut self) -> io::Result<()> {
        let game = self.controller.game();

        match game.state() {
            GameState::Start => {
                self.renderer.render_start_screen(game.high_score())?;
            }
            GameState::Playing => {
                self.renderer.render_game(game)?;
            }
            GameState::GameOver => {
                self.renderer
                    .render_game_over(game.score(), game.high_score())?;
            }
            GameState::GameClear => {
                self.renderer
                    .render_game_clear(game.score(), game.high_score())?;
            }
            GameState::Paused => {
                self.renderer.render_paused(game)?;
            }
        }

        Ok(())
    }
}

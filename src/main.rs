mod domain;
mod infrastructure;
mod application;

use application::GameLoop;
use std::process;

fn main() {
    // ゲームの設定
    const FIELD_WIDTH: usize = 30;
    const FIELD_HEIGHT: usize = 15;
    const FPS: u32 = 10;

    // ゲームループを初期化して実行
    let mut game_loop = match GameLoop::new(FIELD_WIDTH, FIELD_HEIGHT, FPS) {
        Ok(game_loop) => game_loop,
        Err(e) => {
            eprintln!("Failed to initialize game: {}", e);
            process::exit(1);
        }
    };

    if let Err(e) = game_loop.run() {
        eprintln!("Game error: {}", e);
        process::exit(1);
    }
}

use crate::domain::entity::Game;
use crate::infrastructure::screen_layouts;
use crossterm::{
    cursor,
    execute,
    style::{Color, Print, ResetColor, SetForegroundColor},
    terminal::{self, ClearType},
};
use std::io::{self, Write};

/// ターミナル描画を担当するレンダラー
pub struct Renderer {
    stdout: io::Stdout,
}

impl Renderer {
    pub fn new() -> io::Result<Self> {
        let mut stdout = io::stdout();
        terminal::enable_raw_mode()?;
        execute!(stdout, terminal::Clear(ClearType::All), cursor::Hide)?;
        Ok(Self { stdout })
    }

    /// 画面をクリアする
    pub fn clear(&mut self) -> io::Result<()> {
        execute!(
            self.stdout,
            terminal::Clear(ClearType::All),
            cursor::MoveTo(0, 0)
        )
    }

    /// スタート画面を描画する
    pub fn render_start_screen(&mut self, high_score: u32) -> io::Result<()> {
        self.clear()?;

        let mut y = 0;

        // ロゴ
        for line in screen_layouts::START_SCREEN_LOGO {
            execute!(
                self.stdout,
                cursor::MoveTo(0, y),
                SetForegroundColor(Color::Green),
                Print(line),
                ResetColor
            )?;
            y += 1;
        }

        // ハイスコア
        execute!(
            self.stdout,
            cursor::MoveTo(0, y),
            SetForegroundColor(Color::Green),
            Print(screen_layouts::format_high_score(high_score)),
            ResetColor
        )?;
        y += 2;

        // 指示
        execute!(
            self.stdout,
            cursor::MoveTo(0, y),
            SetForegroundColor(Color::Green),
            Print(screen_layouts::START_SCREEN_INSTRUCTION),
            ResetColor
        )?;
        y += 2;

        // 操作説明
        execute!(
            self.stdout,
            cursor::MoveTo(0, y),
            SetForegroundColor(Color::Green),
            Print(screen_layouts::START_SCREEN_CONTROLS),
            ResetColor
        )?;

        self.stdout.flush()
    }

    /// ゲーム画面を描画する
    pub fn render_game(&mut self, game: &Game) -> io::Result<()> {
        self.clear()?;

        let field = game.field();
        let snake = game.snake();
        let food = game.food();

        // ヘッダー（スコア）
        execute!(
            self.stdout,
            cursor::MoveTo(0, 0),
            SetForegroundColor(Color::Cyan),
            Print(screen_layouts::format_score(game.score(), game.high_score())),
            ResetColor
        )?;

        // フィールドの上辺
        execute!(self.stdout, cursor::MoveTo(0, 2), Print("┌"))?;
        for _ in 0..field.width {
            execute!(self.stdout, Print("──"))?;
        }
        execute!(self.stdout, Print("┐"))?;

        // フィールド内部
        for y in 0..field.height {
            execute!(self.stdout, cursor::MoveTo(0, (y + 3) as u16), Print("│"))?;

            for x in 0..field.width {
                let pos = crate::domain::Position::new(x as i32, y as i32);

                if pos == snake.head() {
                    // スネークの頭
                    execute!(
                        self.stdout,
                        SetForegroundColor(Color::Green),
                        Print("■■"),
                        ResetColor
                    )?;
                } else if snake.contains(&pos) {
                    // スネークの体
                    execute!(
                        self.stdout,
                        SetForegroundColor(Color::DarkGreen),
                        Print("■■"),
                        ResetColor
                    )?;
                } else if pos == food {
                    // 餌
                    execute!(
                        self.stdout,
                        SetForegroundColor(Color::Red),
                        Print("◆◆"),
                        ResetColor
                    )?;
                } else {
                    // 空白
                    execute!(self.stdout, Print("  "))?;
                }
            }

            execute!(self.stdout, Print("│"))?;
        }

        // フィールドの下辺
        execute!(
            self.stdout,
            cursor::MoveTo(0, (field.height + 3) as u16),
            Print("└")
        )?;
        for _ in 0..field.width {
            execute!(self.stdout, Print("──"))?;
        }
        execute!(self.stdout, Print("┘"))?;

        // フッター（操作説明）
        execute!(
            self.stdout,
            cursor::MoveTo(0, (field.height + 5) as u16),
            SetForegroundColor(Color::DarkGrey),
            Print(screen_layouts::GAME_CONTROLS),
            ResetColor
        )?;

        self.stdout.flush()
    }

    /// ゲームオーバー画面を描画する
    pub fn render_game_over(&mut self, score: u32, high_score: u32) -> io::Result<()> {
        self.clear()?;

        let mut y = 0;

        // ロゴ
        for line in screen_layouts::GAME_OVER_LOGO {
            execute!(
                self.stdout,
                cursor::MoveTo(0, y),
                SetForegroundColor(Color::Red),
                Print(line),
                ResetColor
            )?;
            y += 1;
        }

        y += 1;

        // スコア
        execute!(
            self.stdout,
            cursor::MoveTo(0, y),
            SetForegroundColor(Color::White),
            Print(screen_layouts::format_final_score(score)),
            ResetColor
        )?;
        y += 1;

        execute!(
            self.stdout,
            cursor::MoveTo(0, y),
            SetForegroundColor(Color::Yellow),
            Print(screen_layouts::format_high_score_result(high_score)),
            ResetColor
        )?;
        y += 2;

        // 操作説明
        execute!(
            self.stdout,
            cursor::MoveTo(0, y),
            SetForegroundColor(Color::DarkGrey),
            Print(screen_layouts::GAME_OVER_CONTROLS),
            ResetColor
        )?;

        self.stdout.flush()
    }

    /// ゲームクリア画面を描画する
    pub fn render_game_clear(&mut self, score: u32, high_score: u32) -> io::Result<()> {
        self.clear()?;

        let mut y = 0;

        // ロゴ
        for line in screen_layouts::GAME_CLEAR_LOGO {
            execute!(
                self.stdout,
                cursor::MoveTo(0, y),
                SetForegroundColor(Color::Green),
                Print(line),
                ResetColor
            )?;
            y += 1;
        }

        y += 1;

        // スコア
        execute!(
            self.stdout,
            cursor::MoveTo(0, y),
            SetForegroundColor(Color::White),
            Print(screen_layouts::format_final_score_centered(score)),
            ResetColor
        )?;
        y += 1;

        execute!(
            self.stdout,
            cursor::MoveTo(0, y),
            SetForegroundColor(Color::Yellow),
            Print(screen_layouts::format_high_score_centered(high_score)),
            ResetColor
        )?;
        y += 2;

        // 操作説明
        execute!(
            self.stdout,
            cursor::MoveTo(0, y),
            SetForegroundColor(Color::DarkGrey),
            Print(screen_layouts::GAME_CLEAR_CONTROLS),
            ResetColor
        )?;

        self.stdout.flush()
    }

    /// 一時停止画面を描画する
    pub fn render_paused(&mut self, game: &Game) -> io::Result<()> {
        // ゲーム画面を描画した上にPAUSEDを重ねる
        self.render_game(game)?;

        let field = game.field();
        let center_y = (field.height / 2 + 3) as u16;

        execute!(
            self.stdout,
            cursor::MoveTo(field.width as u16 / 2 - 5, center_y),
            SetForegroundColor(Color::Yellow),
            Print(screen_layouts::PAUSED_MESSAGE),
            ResetColor
        )?;

        execute!(
            self.stdout,
            cursor::MoveTo(field.width as u16 / 2 - 8, center_y + 1),
            SetForegroundColor(Color::DarkGrey),
            Print(screen_layouts::PAUSED_INSTRUCTION),
            ResetColor
        )?;

        self.stdout.flush()
    }
}

impl Drop for Renderer {
    fn drop(&mut self) {
        let _ = execute!(
            self.stdout,
            terminal::Clear(ClearType::All),
            cursor::Show,
            cursor::MoveTo(0, 0)
        );
        let _ = terminal::disable_raw_mode();
    }
}

impl Default for Renderer {
    fn default() -> Self {
        Self::new().expect("Failed to initialize renderer")
    }
}

/// スタート画面のASCIIアート
pub const START_SCREEN_LOGO: &[&str] = &[
    "",
    "  ███████╗███╗   ██╗ █████╗ ██╗  ██╗███████╗",
    "  ██╔════╝████╗  ██║██╔══██╗██║ ██╔╝██╔════╝",
    "  ███████╗██╔██╗ ██║███████║█████╔╝ █████╗  ",
    "  ╚════██║██║╚██╗██║██╔══██║██╔═██╗ ██╔══╝  ",
    "  ███████║██║ ╚████║██║  ██║██║  ██╗███████╗",
    "  ╚══════╝╚═╝  ╚═══╝╚═╝  ╚═╝╚═╝  ╚═╝╚══════╝",
    "",
    "              SNAKE GAME",
    "",
];

pub const START_SCREEN_INSTRUCTION: &str = "       Press Any Key to Start";
pub const START_SCREEN_CONTROLS: &str = "         ↑↓←→: Move | Q: Quit";

/// ゲームオーバー画面のASCIIアート
pub const GAME_OVER_LOGO: &[&str] = &[
    "",
    "",
    "  ██████╗  █████╗ ███╗   ███╗███████╗",
    " ██╔════╝ ██╔══██╗████╗ ████║██╔════╝",
    " ██║  ███╗███████║██╔████╔██║█████╗  ",
    " ██║   ██║██╔══██║██║╚██╔╝██║██╔══╝  ",
    " ╚██████╔╝██║  ██║██║ ╚═╝ ██║███████╗",
    "  ╚═════╝ ╚═╝  ╚═╝╚═╝     ╚═╝╚══════╝",
    "",
    "  ██████╗ ██╗   ██╗███████╗██████╗ ",
    " ██╔═══██╗██║   ██║██╔════╝██╔══██╗",
    " ██║   ██║██║   ██║█████╗  ██████╔╝",
    " ██║   ██║╚██╗ ██╔╝██╔══╝  ██╔══██╗",
    " ╚██████╔╝ ╚████╔╝ ███████╗██║  ██║",
    "  ╚═════╝   ╚═══╝  ╚══════╝╚═╝  ╚═╝",
    "",
];

pub const GAME_OVER_CONTROLS: &str = "     R: Restart | Q: Quit";

/// ゲームクリア画面のASCIIアート
pub const GAME_CLEAR_LOGO: &[&str] = &[
    "",
    "",
    "  ██████╗ ██████╗ ███╗   ██╗ ██████╗ ██████╗  █████╗ ████████╗███████╗",
    " ██╔════╝██╔═══██╗████╗  ██║██╔════╝ ██╔══██╗██╔══██╗╚══██╔══╝██╔════╝",
    " ██║     ██║   ██║██╔██╗ ██║██║  ███╗██████╔╝███████║   ██║   ███████╗",
    " ██║     ██║   ██║██║╚██╗██║██║   ██║██╔══██╗██╔══██║   ██║   ╚════██║",
    " ╚██████╗╚██████╔╝██║ ╚████║╚██████╔╝██║  ██║██║  ██║   ██║   ███████║",
    "  ╚═════╝ ╚═════╝ ╚═╝  ╚═══╝ ╚═════╝ ╚═╝  ╚═╝╚═╝  ╚═╝   ╚═╝   ╚══════╝",
    "",
    "                      YOU WIN!",
    "",
];

pub const GAME_CLEAR_CONTROLS: &str = "            R: Restart | Q: Quit";

/// ゲーム中の操作説明
pub const GAME_CONTROLS: &str = "↑↓←→: Move | Q: Quit | R: Restart | P: Pause";

/// 一時停止メッセージ
pub const PAUSED_MESSAGE: &str = "  PAUSED  ";
pub const PAUSED_INSTRUCTION: &str = "Press P to Resume";

/// スコア表示のフォーマット
pub fn format_score(score: u32, high_score: u32) -> String {
    format!("Score: {}  High Score: {}", score, high_score)
}

pub fn format_high_score(high_score: u32) -> String {
    format!("         High Score: {}", high_score)
}

pub fn format_final_score(score: u32) -> String {
    format!("       Final Score: {}", score)
}

pub fn format_high_score_result(high_score: u32) -> String {
    format!("       High Score: {}", high_score)
}

pub fn format_final_score_centered(score: u32) -> String {
    format!("              Final Score: {}", score)
}

pub fn format_high_score_centered(high_score: u32) -> String {
    format!("              High Score: {}", high_score)
}

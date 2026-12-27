#![forbid(unsafe_code)]
mod convert;
mod encode;
mod probe;
mod process;
pub use convert::{Outcome, check_folder};
pub use encode::{Kind, Mode, Plan};
pub use probe::{Info, Rate};
pub use process::{Cancel, Tools};
pub const IMAGES: &[&str] = &["jpg", "jpeg", "png", "webp", "bmp"];
pub const EXTENSIONS: &[&str] = &[
    "mp4", "mov", "mkv", "webm", "avi", "gif", "jpg", "jpeg", "png", "webp", "bmp",
];
pub const TARGET: f64 = 2.95;
pub fn supported(p: &std::path::Path) -> bool {
    p.is_file()
        && p.extension()
            .is_some_and(|x| EXTENSIONS.iter().any(|e| x.eq_ignore_ascii_case(e)))
}

#[derive(Debug)]
pub enum Failure {
    Cancelled,
    Encoder(String),
    Message(String),
}
impl std::fmt::Display for Failure {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Self::Cancelled => "Отмена",
            Self::Encoder(_) => "Ошибка ffmpeg",
            Self::Message(s) => s,
        })
    }
}
impl std::error::Error for Failure {}
impl From<std::io::Error> for Failure {
    fn from(e: std::io::Error) -> Self {
        Self::Message(format!("Не удалось сохранить файл: {e}"))
    }
}

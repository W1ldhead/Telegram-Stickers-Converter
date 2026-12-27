use stickermaker::Kind;
use winreg::{RegKey, enums::HKEY_CURRENT_USER};
const KEY: &str = r"Software\StickerMaker\StickerMaker";
#[derive(Default, Clone, PartialEq)]
pub struct Settings {
    pub kind: Kind,
    pub folder: String,
}
impl Settings {
    pub fn load() -> Self {
        let Ok(k) = RegKey::predef(HKEY_CURRENT_USER).open_subkey(KEY) else {
            return Self::default();
        };
        Self {
            kind: if k.get_value::<String, _>("kind").as_deref().ok() == Some("emoji") {
                Kind::Emoji
            } else {
                Kind::Sticker
            },
            folder: k.get_value("out_dir").unwrap_or_default(),
        }
    }
    pub fn save(&self, previous: &mut Self) -> std::io::Result<()> {
        if cfg!(test) || self == previous {
            return Ok(());
        }
        let (k, _) = RegKey::predef(HKEY_CURRENT_USER).create_subkey(KEY)?;
        if self.kind != previous.kind {
            k.set_value("kind", &self.kind.name())?;
        }
        if self.folder != previous.folder {
            k.set_value("out_dir", &self.folder.trim())?;
        }
        *previous = self.clone();
        Ok(())
    }
}

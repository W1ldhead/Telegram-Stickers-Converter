use crate::{Failure, Info, Rate, TARGET, Tools};
use std::{path::Path, process::Command};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Kind {
    #[default]
    Sticker,
    Emoji,
}
impl Kind {
    pub fn name(self) -> &'static str {
        match self {
            Self::Sticker => "sticker",
            Self::Emoji => "emoji",
        }
    }
    pub fn side(self) -> u32 {
        if self == Self::Emoji { 100 } else { 512 }
    }
    pub fn content(self, w: u32, h: u32) -> (u32, u32) {
        let s = self.side();
        let scaled =
            |a: u32, b: u32| ((a as f64 * s as f64 / b.max(1) as f64).round() as u32).max(1);
        if w >= h {
            (s, scaled(h, w))
        } else {
            (scaled(w, h), s)
        }
    }
    pub fn pad(self, i: &Info) -> bool {
        self == Self::Emoji && self.content(i.width, i.height) != (100, 100)
    }
}
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Mode {
    #[default]
    First,
    Start,
    Speed,
}
#[derive(Debug, Clone, Copy, Default)]
pub struct Plan {
    pub kind: Kind,
    pub mode: Mode,
    pub start: f64,
}
impl Plan {
    pub fn validate(self, i: &Info) -> Result<(), Failure> {
        if self.mode == Mode::Start && !(0.0..i.duration).contains(&self.start) {
            return Err(Failure::Message("Начало дальше конца видео".into()));
        }
        Ok(())
    }
    pub fn duration(self, i: &Info) -> f64 {
        (i.duration
            - if self.mode == Mode::Start {
                self.start
            } else {
                0.
            })
        .min(TARGET)
    }
    pub(crate) fn command(
        self,
        tools: &Tools,
        i: &Info,
        dst: &Path,
        crf: u8,
        rate: Rate,
    ) -> Command {
        let mut cmd = tools.command("ffmpeg.exe");
        cmd.args([
            "-hide_banner",
            "-nostdin",
            "-y",
            "-protocol_whitelist",
            "file,pipe",
        ]);
        let long = i.duration > TARGET;
        if long && self.mode == Mode::Start && self.start > 0. {
            cmd.args(["-ss", &format!("{:.3}", self.start)]);
        }
        if i.codec == "vp9" {
            cmd.args(["-c:v", "libvpx-vp9"]);
        }
        if i.image {
            cmd.args(["-loop", "1", "-framerate", &rate.ratio()]);
        }
        cmd.arg("-i").arg(&i.path);
        let mut filters = Vec::new();
        if long && self.mode == Mode::Speed {
            filters.push(format!("setpts=PTS*{TARGET}/{:.6}", i.duration));
        }
        let s = self.kind.side();
        filters.push(format!("fps={}", rate.ratio()));
        filters.push(format!(
            "scale={s}:{s}:force_original_aspect_ratio=decrease:flags=lanczos"
        ));
        let pad = self.kind.pad(i);
        if pad {
            filters.push("format=yuva420p".into());
            filters.push(format!("pad={s}:{s}:(ow-iw)/2:(oh-ih)/2:color=black@0"));
        }
        let fmt = if pad || i.alpha {
            "yuva420p"
        } else {
            "yuv420p"
        };
        let duration = if i.image {
            format!("{:.1}", self.duration(i))
        } else {
            TARGET.to_string()
        };
        cmd.args([
            "-map",
            "0:v:0",
            "-t",
            &duration,
            "-an",
            "-sn",
            "-dn",
            "-map_metadata",
            "-1",
            "-vf",
            &filters.join(","),
            "-c:v",
            "libvpx-vp9",
            "-crf",
            &crf.to_string(),
            "-b:v",
            "0",
            "-row-mt",
            "1",
            "-pix_fmt",
            fmt,
            "-f",
            "webm",
            "-progress",
            "pipe:1",
            "-nostats",
        ])
        .arg(dst);
        cmd
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn geometry() {
        assert_eq!(Kind::Emoji.content(277, 276), (100, 100));
        assert_eq!(Kind::Emoji.content(960, 1280), (75, 100));
        assert_eq!(Kind::Sticker.content(300, 200), (512, 341));
        assert_eq!(Kind::Sticker.content(1, 9999), (1, 512));
    }
}

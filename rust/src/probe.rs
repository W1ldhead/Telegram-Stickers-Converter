use crate::{Cancel, Failure, IMAGES, Tools, process::run};
use serde_json::Value;
use std::path::{Path, PathBuf};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Rate(u32, u32);
impl Rate {
    pub fn whole(n: u32) -> Self {
        Self(n, 1)
    }
    pub fn value(self) -> f64 {
        self.0 as f64 / self.1 as f64
    }
    pub fn ratio(self) -> String {
        format!("{}/{}", self.0, self.1)
    }
    pub fn label(self) -> String {
        let x = self.value();
        if (x - x.round()).abs() < 0.01 {
            format!("{x:.0}")
        } else {
            format!("{x:.2}")
        }
    }
    fn parse(v: &Value) -> Option<Self> {
        let s = v.as_str()?;
        let (a, b) = s.split_once('/').unwrap_or((s, "1"));
        let (a, b) = (a.parse::<u32>().ok()?, b.parse::<u32>().ok()?);
        if a == 0 || b == 0 {
            return None;
        }
        let (mut x, mut y) = (a, b);
        while y != 0 {
            (x, y) = (y, x % y);
        }
        Some(Self(a / x, b / x))
    }
}
#[derive(Debug, Clone)]
pub struct Info {
    pub path: PathBuf,
    pub width: u32,
    pub height: u32,
    pub duration: f64,
    pub fps: Rate,
    pub vfr: bool,
    pub codec: String,
    pub pix_fmt: String,
    pub audio: bool,
    pub alpha: bool,
    pub rotation: i32,
    pub format: String,
    pub size: u64,
    pub image: bool,
}
const READ: &str = "Не удалось прочитать файл";
fn bad() -> Failure {
    Failure::Message(READ.into())
}
fn number(v: &Value) -> Option<f64> {
    v.as_f64()
        .or_else(|| v.as_str()?.parse().ok())
        .filter(|x| x.is_finite())
}
fn tag<'a>(s: &'a Value, k: &str) -> Option<&'a Value> {
    s["tags"]
        .as_object()?
        .iter()
        .find(|(n, _)| n.eq_ignore_ascii_case(k))
        .map(|(_, v)| v)
}
fn rotation(s: &Value) -> i32 {
    s["side_data_list"]
        .as_array()
        .and_then(|a| a.iter().find_map(|x| number(&x["rotation"])))
        .or_else(|| number(tag(s, "rotate")?))
        .unwrap_or_default()
        .round_ties_even() as i32
}
impl Tools {
    fn json(&self, path: &Path, args: &[&str], timeout: u64, c: &Cancel) -> Result<Value, Failure> {
        let mut cmd = self.command("ffprobe.exe");
        cmd.args(["-v", "error", "-protocol_whitelist", "file,pipe"])
            .args(args)
            .args(["-of", "json"])
            .arg(path);
        let mut data = String::new();
        run(&mut cmd, c, Some(timeout), |l| data.push_str(l)).map_err(|e| {
            if matches!(e, Failure::Cancelled) {
                e
            } else {
                bad()
            }
        })?;
        serde_json::from_str(&data).map_err(|_| bad())
    }
    fn gif_alpha(&self, p: &Path, c: &Cancel) -> bool {
        let mut cmd = self.command("ffmpeg.exe");
        cmd.args([
            "-hide_banner",
            "-nostdin",
            "-protocol_whitelist",
            "file,pipe",
            "-i",
        ])
        .arg(p)
        .args([
            "-vf",
            "alphaextract,signalstats,metadata=print:key=lavfi.signalstats.YMIN:file=-",
            "-f",
            "null",
            "-",
        ]);
        let mut min = None;
        let _ = run(&mut cmd, c, Some(60), |line| {
            if let Some(v) = line
                .trim()
                .strip_prefix("lavfi.signalstats.YMIN=")
                .and_then(|s| s.parse::<f64>().ok())
            {
                min = Some(v.min(min.unwrap_or(255.0)));
            }
        });
        min.is_none_or(|v| v < 255.)
    }
    pub fn probe(&self, p: &Path, c: &Cancel) -> Result<Info, Failure> {
        let p = std::path::absolute(p).map_err(|_| bad())?;
        let data = self.json(&p, &["-show_streams", "-show_format"], 60, c)?;
        let streams = data["streams"].as_array().ok_or_else(bad)?;
        let v = streams
            .iter()
            .find(|v| {
                v["codec_type"] == "video"
                    && v["disposition"]["attached_pic"]
                        .as_i64()
                        .unwrap_or_default()
                        == 0
            })
            .ok_or_else(bad)?;
        let dim = |k: &str| {
            v[k].as_u64()
                .and_then(|x| u32::try_from(x).ok())
                .filter(|x| *x > 0)
                .ok_or_else(bad)
        };
        let (mut width, mut height) = (dim("width")?, dim("height")?);
        let fmt = &data["format"];
        let format = fmt["format_name"].as_str().unwrap_or_default().to_owned();
        let image = p
            .extension()
            .is_some_and(|e| IMAGES.iter().any(|x| e.eq_ignore_ascii_case(x)))
            && (format == "image2" || format.ends_with("_pipe"));
        let mut rot = rotation(v);
        if image
            && rot == 0
            && let Ok(frames) = self.json(
                &p,
                &[
                    "-select_streams",
                    "v:0",
                    "-show_frames",
                    "-read_intervals",
                    "%+#1",
                    "-show_entries",
                    "frame_side_data",
                ],
                30,
                c,
            )
        {
            rot = rotation(&frames["frames"][0]);
        }
        if rot.unsigned_abs() % 180 == 90 {
            std::mem::swap(&mut width, &mut height)
        }
        let (duration, fps, vfr) = if image {
            (1., Rate::whole(30), false)
        } else {
            let duration = [fmt, v]
                .iter()
                .find_map(|x| number(&x["duration"]).filter(|n| *n > 0.))
                .ok_or_else(|| Failure::Message(format!("{READ}: неизвестна длительность")))?;
            let avg = Rate::parse(&v["avg_frame_rate"]);
            let real = Rate::parse(&v["r_frame_rate"]);
            let fps = avg
                .or(real)
                .ok_or_else(|| Failure::Message(format!("{READ}: неизвестна частота кадров")))?;
            (
                duration,
                fps,
                avg.zip(real)
                    .is_some_and(|(a, r)| (a.value() - r.value()).abs() > 0.01 * r.value()),
            )
        };
        let codec = v["codec_name"].as_str().unwrap_or_default().to_owned();
        let pix_fmt = v["pix_fmt"].as_str().unwrap_or_default().to_owned();
        let mut alpha = [
            "yuva", "rgba", "bgra", "argb", "abgr", "gbrap", "ya8", "ya16",
        ]
        .iter()
        .any(|m| pix_fmt.to_lowercase().contains(m))
            || tag(v, "alpha_mode").is_some_and(|x| x == "1" || x == 1);
        if alpha && codec == "gif" {
            alpha = self.gif_alpha(&p, c);
        }
        c.check()?;
        let size = p.metadata().map_err(|_| bad())?.len();
        Ok(Info {
            path: p,
            width,
            height,
            duration,
            fps,
            vfr,
            codec,
            pix_fmt,
            audio: streams.iter().any(|v| v["codec_type"] == "audio"),
            alpha,
            rotation: rot,
            format,
            size,
            image,
        })
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    #[test]
    fn fractions() {
        assert_eq!(
            Rate::parse(&json!("60000/2002")).unwrap().ratio(),
            "30000/1001"
        );
        for f in ["N/A", "0/0", "1/0", "0/1", "-3/1"] {
            assert!(Rate::parse(&json!(f)).is_none());
        }
    }
    #[test]
    fn rotations() {
        assert_eq!(rotation(&json!({"tags":{"ROTATE":"90"}})), 90);
        assert_eq!(
            rotation(&json!({"side_data_list":[{"rotation":-90}],"tags":{"rotate":"180"}})),
            -90
        );
    }
}

use flate2::read::GzDecoder;
use std::{
    fs::File,
    io::{self, BufWriter, Write},
};
use stickermaker::{Cancel, Tools};
macro_rules! binaries {
 ($($name:literal),*) => {&[$(($name,include_bytes!(concat!("../assets/bin/",$name,".gz")) as &[u8])),*]};
}
const FILES: &[(&str, &[u8])] = binaries!(
    "ffmpeg.exe",
    "ffprobe.exe",
    "avcodec-62.dll",
    "avdevice-62.dll",
    "avfilter-11.dll",
    "avformat-62.dll",
    "avutil-60.dll",
    "swresample-6.dll",
    "swscale-9.dll"
);

pub struct Bundle {
    pub tools: Tools,
    _dir: tempfile::TempDir,
}
impl Bundle {
    pub fn unpack(cancel: &Cancel) -> io::Result<Self> {
        let dir = tempfile::Builder::new()
            .prefix("StickerMaker-bin-")
            .tempdir()?;
        for &(name, compressed) in FILES {
            if cancel.stopped() {
                return Err(io::Error::other("Отмена"));
            }
            let mut output =
                BufWriter::with_capacity(256 * 1024, File::create_new(dir.path().join(name))?);
            io::copy(&mut GzDecoder::new(compressed), &mut output)?;
            output.flush()?;
        }
        let tools = Tools(dir.path().to_owned());
        tools.check().map_err(io::Error::other)?;
        Ok(Self { tools, _dir: dir })
    }
}

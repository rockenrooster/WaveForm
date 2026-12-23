//! ffmpeg sink: raw frames in, RGB or already the encoder's own NV12, YouTube-ready MP4 out. Encoded on the CPU (x264), or, when Settings ask for it ([video]
//! encoder = "gpu"), by the graphics card's own H.264 encoder: NVIDIA NVENC, AMD AMF or Intel Quick Sync, the first one
//! gpu_encoder() finds working.

use std::io::{Read, Write};
use std::process::{Child, ChildStdin, Command, Output, Stdio};
use std::sync::OnceLock;
use std::sync::mpsc::{Receiver, SyncSender, channel, sync_channel};
use std::time::{Duration, Instant};

/// Everything a child writes to a pipe, read with `read`, never `read_to_end`: std reads a child's pipe to its end with a
/// synchronous read of a handle it opened for asynchronous ones, and ends this whole process when that read is still pending
/// (0xC0000409, the crash of WaveForm 0.1.0.11 and 0.1.0.12 on a user's PC: ui/src/engine.rs, read_tail).
fn drain(mut pipe: impl Read) -> std::io::Result<Vec<u8>> {
    let (mut all, mut chunk) = (Vec::new(), vec![0u8; 1 << 16]);
    loop {
        match pipe.read(&mut chunk) {
            Ok(0) => return Ok(all),
            Ok(n) => all.extend_from_slice(&chunk[..n]),
            Err(e) if e.kind() == std::io::ErrorKind::Interrupted => {}
            Err(e) => return Err(e),
        }
    }
}

/// The command run to its end, its output caught; an error when it cannot start or takes longer than `most`.
pub fn output(cmd: &mut Command, most: Duration) -> std::io::Result<Output> {
    let mut child = cmd.stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::piped()).spawn()?;
    let (out, err) = (child.stdout.take().unwrap(), child.stderr.take().unwrap());
    let reader = std::thread::spawn(move || drain(out));
    let errors = std::thread::spawn(move || drain(err));
    let started = Instant::now();
    let status = loop {
        if let Some(s) = child.try_wait()? {
            break s;
        }
        if started.elapsed() > most {
            let _ = child.kill();
            let _ = child.wait();
            return Err(std::io::Error::new(std::io::ErrorKind::TimedOut, format!("it took longer than {} seconds", most.as_secs())));
        }
        std::thread::sleep(Duration::from_millis(5));
    };
    let read = |t: std::thread::JoinHandle<std::io::Result<Vec<u8>>>| t.join().unwrap_or_else(|_| Ok(Vec::new()));
    Ok(Output { status, stdout: read(reader)?, stderr: read(errors)? })
}

fn probe(args: &[&str], path: &str) -> String {
    let r = Command::new("ffprobe").args(["-v", "error"]).args(args).args(["-of", "csv=p=0", path]).stdin(Stdio::null()).output();
    r.map(|r| String::from_utf8_lossy(&r.stdout).trim().to_owned()).unwrap_or_default()
}

/// The song's audio codec, as ffprobe names it.
pub fn audio_codec(path: &str) -> String {
    probe(&["-select_streams", "a:0", "-show_entries", "stream=codec_name"], path)
}

/// A song file's length in seconds; 180 when ffprobe cannot say.
pub fn duration(path: &str) -> f64 {
    probe(&["-show_entries", "format=duration"], path).parse().unwrap_or(180.0)
}

/// ffprobe can be started.
pub fn has_ffprobe() -> bool {
    Command::new("ffprobe").arg("-version").stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()).status().is_ok()
}

/// A graphics card's encoder: its maker, ffmpeg's name for it, and the settings it works with here.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Gpu {
    pub maker: &'static str,
    pub codec: &'static str,
    pub args: &'static [&'static str],
}

type Modes = &'static [&'static [&'static str]];

/// The graphics cards' H.264 encoders, in the order they are tried: on a computer with two (a laptop's Intel graphics beside
/// an NVIDIA or AMD card), the separate card's is the better one and comes first. Each lists its settings from the best mode a
/// recent driver has to plainer ones; the first that encodes a test clip that decodes as it went in is used. Every frame has
/// the same quantizer, "{qp}": the quality preset's gpu_qp (config.toml), measured against x264 CRF 16 per preset (2026-12-12, AMD RX
/// 9070 XT: the same or better VMAF and dark-area grain on every look; `dev encoder-check` measures with these too). NVENC and
/// Quick Sync would weight I and B frames differently by default: the factors make them equal, as AMF's three QPs do.
pub const GPU_ENCODERS: [(&str, &str, Modes); 3] = [
    (
        "NVIDIA",
        "h264_nvenc",
        &[
            &[
                "-preset",
                "p7",
                "-tune",
                "hq",
                "-rc",
                "constqp",
                "-qp",
                "{qp}",
                "-i_qfactor",
                "1",
                "-i_qoffset",
                "0",
                "-b_qfactor",
                "1",
                "-b_qoffset",
                "0",
                "-bf",
                "2",
            ],
            &["-preset", "slow", "-rc", "constqp", "-qp", "{qp}", "-i_qfactor", "1", "-i_qoffset", "0", "-b_qfactor", "1", "-b_qoffset", "0"],
        ],
    ),
    (
        "AMD",
        "h264_amf",
        &[
            &["-usage", "high_quality", "-quality", "quality", "-rc", "cqp", "-qp_i", "{qp}", "-qp_p", "{qp}", "-qp_b", "{qp}", "-bf", "2"],
            &["-usage", "transcoding", "-quality", "quality", "-rc", "cqp", "-qp_i", "{qp}", "-qp_p", "{qp}", "-qp_b", "{qp}"],
        ],
    ),
    (
        "Intel",
        "h264_qsv",
        &[
            &["-preset", "veryslow", "-q:v", "{qp}", "-i_qfactor", "1", "-i_qoffset", "0", "-b_qfactor", "1", "-b_qoffset", "0", "-bf", "2"],
            &["-q:v", "{qp}", "-i_qfactor", "1", "-i_qoffset", "0", "-b_qfactor", "1", "-b_qoffset", "0"],
        ],
    ),
];

fn with_qp(args: &[&str], qp: i64) -> Vec<String> {
    args.iter().map(|a| a.replace("{qp}", &qp.to_string())).collect()
}

/// The number after "average:" in ffmpeg's psnr line (infinite when the pictures are the same).
fn average_psnr(said: &str) -> Option<f64> {
    let line = said.lines().find(|l| l.contains("PSNR ") && l.contains("average:"))?;
    let v = line.split("average:").nth(1)?.split_whitespace().next()?;
    if v == "inf" { Some(f64::INFINITY) } else { v.parse().ok() }
}

/// These settings encode a second of a test picture, and it decodes as it went in (PSNR over 30 dB). A mode a driver lacks
/// fails to start; one it gets wrong writes a broken stream, which only decoding shows (AMD's HEVC "high_quality" on a 2026 driver wrote
/// a green picture and said nothing).
fn works(codec: &str, args: &[&str]) -> bool {
    const SRC: [&str; 4] = ["-f", "lavfi", "-i", "testsrc2=size=640x360:rate=30:duration=1"];
    let dir = std::env::temp_dir().join(format!("waveform-probe-{}-{codec}", std::process::id()));
    if std::fs::create_dir_all(&dir).is_err() {
        return false;
    }
    let out = dir.join("probe.mp4");
    let minute = Duration::from_secs(60);
    let made = output(
        Command::new("ffmpeg")
            .args(["-y", "-hide_banner", "-loglevel", "error"])
            .args(SRC)
            .args(["-vf", "format=nv12", "-c:v", codec])
            .args(with_qp(args, 20))
            .args(["-g", "15"])
            .arg(&out),
        minute,
    );
    let whole = made.is_ok_and(|r| r.status.success()) && std::fs::metadata(&out).is_ok_and(|m| m.len() >= 2000);
    let db = whole
        .then(|| {
            let compared = output(
                Command::new("ffmpeg").args(["-hide_banner", "-i"]).arg(&out).args(SRC).args([
                    "-lavfi",
                    "[0:v]setpts=N/(30*TB)[a];[1:v]setpts=N/(30*TB)[b];[a][b]psnr",
                    "-f",
                    "null",
                    "-",
                ]),
                minute,
            );
            average_psnr(&String::from_utf8_lossy(&compared.ok()?.stderr))
        })
        .flatten();
    let _ = std::fs::remove_dir_all(&dir);
    db.is_some_and(|db| db > 30.0)
}

/// The first graphics card encoder that works here, or None. Found once per process: a second or two (a test encode per mode
/// tried).
pub fn gpu_encoder() -> Option<Gpu> {
    static FOUND: OnceLock<Option<Gpu>> = OnceLock::new();
    *FOUND.get_or_init(|| {
        let listed = output(Command::new("ffmpeg").args(["-hide_banner", "-encoders"]), Duration::from_secs(30)).ok()?;
        let listed = String::from_utf8_lossy(&listed.stdout).into_owned();
        let here = GPU_ENCODERS.iter().filter(|e| listed.contains(&format!(" {} ", e.1)));
        here.flat_map(|&(maker, codec, modes)| modes.iter().map(move |&args| Gpu { maker, codec, args })).find(|g| works(g.codec, g.args))
    })
}

/// The video encoder's ffmpeg arguments, and the pixel format it is given: x264 at crf, or the graphics card's with every frame
/// at quantizer qp.
pub fn video_args(fps: usize, crf: i64, preset: &str, gpu: Option<&Gpu>, qp: i64) -> (Vec<String>, &'static str) {
    let own = |v: &[&str]| v.iter().map(|s| s.to_string()).collect::<Vec<String>>();
    let (gop, crf) = ((fps / 2).to_string(), crf.to_string());
    match gpu {
        Some(g) => {
            let mut v = own(&["-c:v", g.codec]);
            v.extend(with_qp(g.args, qp));
            v.extend(own(&[
                "-profile:v",
                "high",
                "-g",
                &gop,
                "-color_primaries",
                "bt709",
                "-color_trc",
                "bt709",
                "-colorspace",
                "bt709",
                "-color_range",
                "tv",
            ]));
            (v, "nv12") // what every card's encoder takes; the same samples as yuv420p
        }
        None => (own(&["-c:v", "libx264", "-preset", preset, "-crf", &crf, "-g", &gop, "-bf", "2"]), "yuv420p"),
    }
}

/// What encoded a video, in the words the sidecar and the log keep.
pub fn describe(gpu: Option<&Gpu>, crf: i64, qp: i64) -> String {
    gpu.map_or_else(|| format!("CPU (x264, CRF {crf})"), |g| format!("{} graphics card ({}, QP {qp})", g.maker, g.codec))
}

/// How the frames come.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Frames {
    /// w x h x 3 bytes: ffmpeg makes the encoder's of them
    Rgb,
    /// w x h x 3 / 2 bytes, BT.709, 16 to 235: the graphics card made them (waveform_gpu::Handover)
    Nv12,
}

/// What a video is made with.
#[derive(Clone, Copy, Debug)]
pub struct Job<'a> {
    pub out: &'a str,
    pub w: usize,
    pub h: usize,
    pub fps: usize,
    /// what a frame is given as
    pub frames: Frames,
    pub audio: &'a str,
    /// always passed on: it also trims the silence the old pipeline padded on
    pub duration: f64,
    pub start: f64,
    /// seconds of picture before the sound: silence is put before it (and it is encoded anew, whatever it was)
    pub lead: f64,
    pub crf: i64,
    pub preset: &'a str,
    pub gpu: Option<&'a Gpu>,
    pub qp: i64,
    /// the video file's own title and artist tags; "": none
    pub title: &'a str,
    pub artist: &'a str,
}

/// ffmpeg at work: takes a frame's bytes at a time, as the job says they come, the top row first. Killed when dropped before its end.
pub struct Encoder {
    child: Child,
    stdin: Option<ChildStdin>,
}

impl Encoder {
    /// H.264 High, 4:2:0, closed GOP of fps/2, 2 B-frames, +faststart: YouTube's upload spec.
    /// - The scale filter is told BT.709 + limited range explicitly (older ffmpeg converts RGB with the BT.601 matrix by
    ///   default and every colour comes out slightly wrong).
    /// - setparams tags the frames. On ffmpeg 7+ the -color_primaries / -color_trc output options alone leave the stream tagged
    ///   "unknown". A graphics card encoder gets both.
    /// - AAC audio is stream-copied (no second lossy generation); anything else becomes AAC 384k.
    pub fn open(j: &Job) -> Result<Encoder, String> {
        let late = format!("adelay={:.0}:all=1", 1000.0 * j.lead);
        let audio: &[&str] = match () {
            () if j.lead > 0.0 => &["aac", "-b:a", "384k", "-af", &late],
            () if audio_codec(j.audio) == "aac" => &["copy"],
            () => &["aac", "-b:a", "384k"],
        };
        let (video, pix) = video_args(j.fps, j.crf, j.preset, j.gpu, j.qp);
        let (given, made): (&[&str], &str) = match j.frames {
            Frames::Rgb => (&["rgb24"], "scale=out_color_matrix=bt709:out_range=tv:flags=accurate_rnd+full_chroma_int,"),
            Frames::Nv12 => (&["nv12", "-color_range", "tv", "-colorspace", "bt709"], ""),
        };
        let mut cmd = Command::new("ffmpeg");
        cmd.args(["-y", "-hide_banner", "-loglevel", "error", "-f", "rawvideo", "-pix_fmt"])
            .args(given)
            .args(["-s", &format!("{}x{}", j.w, j.h), "-r", &j.fps.to_string(), "-i", "-"])
            .args(["-ss", &format!("{:.3}", j.start), "-i", j.audio, "-map", "0:v:0", "-map", "1:a:0", "-vf"])
            .arg(format!("{made}format={pix},setparams=range=tv:colorspace=bt709:color_primaries=bt709:color_trc=bt709"))
            .args(video)
            .arg("-c:a")
            .args(audio)
            .args(["-t", &format!("{:.3}", j.duration + j.lead), "-map_metadata", "-1"]); // the names below, and nothing else of the song file's
        for (key, value) in [("title", j.title), ("artist", j.artist)] {
            if !value.is_empty() {
                cmd.args(["-metadata", &format!("{key}={value}")]);
            }
        }
        cmd.args(["-movflags", "+faststart", j.out]);
        #[cfg(windows)]
        {
            // Own process group: Ctrl+C in the console reaches only this program, which then kills ffmpeg and deletes the partial
            // file. Otherwise ffmpeg dies first and the failed write can look like an ordinary encoder error.
            use std::os::windows::process::CommandExt;
            cmd.creation_flags(0x0000_0200);
        }
        let mut child = cmd.stdin(Stdio::piped()).stdout(Stdio::null()).spawn().map_err(|e| format!("ffmpeg could not be started: {e}"))?;
        let stdin = child.stdin.take();
        Ok(Encoder { child, stdin })
    }

    /// One frame. An error: ffmpeg has gone.
    pub fn write(&mut self, frame: &[u8]) -> std::io::Result<()> {
        self.stdin.as_mut().map_or_else(|| Err(std::io::ErrorKind::BrokenPipe.into()), |s| s.write_all(frame))
    }

    /// No more frames: waits for the file to be whole. Its exit code (0: made).
    pub fn finish(&mut self) -> std::io::Result<i32> {
        self.stdin = None;
        Ok(self.child.wait()?.code().unwrap_or(-1))
    }
}

impl Drop for Encoder {
    fn drop(&mut self) {
        self.stdin = None;
        if matches!(self.child.try_wait(), Ok(None)) {
            let _ = self.child.kill();
            let _ = self.child.wait();
        }
    }
}

/// An encoder on a thread of its own: the next frame is drawn while this one is written. A few frames wait at most. Dropped before
/// its end, it ends ffmpeg first.
pub struct Writer {
    tx: Option<SyncSender<Vec<u8>>>,
    /// buffers written, to be filled again
    spare: Receiver<Vec<u8>>,
    thread: Option<std::thread::JoinHandle<(Encoder, Option<usize>)>>,
}

impl Writer {
    pub fn new(mut enc: Encoder) -> Writer {
        let (tx, frames) = sync_channel::<Vec<u8>>(3);
        let (back, spare) = channel();
        let thread = std::thread::spawn(move || {
            for (i, px) in frames.iter().enumerate() {
                if enc.write(&px).is_err() {
                    return (enc, Some(i));
                }
                let _ = back.send(px);
            }
            (enc, None)
        });
        Writer { tx: Some(tx), spare, thread: Some(thread) }
    }

    /// A buffer for the next frame: one written before, or a new one.
    pub fn buffer(&self) -> Vec<u8> {
        self.spare.try_recv().unwrap_or_default()
    }

    /// One more frame. Err: ffmpeg has gone, at this frame.
    pub fn write(&mut self, px: Vec<u8>) -> Result<(), usize> {
        if self.tx.as_ref().is_some_and(|tx| tx.send(px).is_ok()) { Ok(()) } else { Err(self.end().1.unwrap_or(0)) }
    }

    fn end(&mut self) -> (Option<Encoder>, Option<usize>) {
        self.tx = None;
        self.thread.take().and_then(|t| t.join().ok()).map_or((None, None), |(enc, stopped)| (Some(enc), stopped))
    }

    /// No more frames: waits for the file to be whole. ffmpeg's exit code (0: made), or the frame it had gone at.
    pub fn finish(mut self) -> Result<std::io::Result<i32>, usize> {
        match self.end() {
            (_, Some(i)) => Err(i),
            (Some(mut enc), None) => Ok(enc.finish()),
            (None, None) => Err(0),
        }
    }
}

impl Drop for Writer {
    fn drop(&mut self) {
        self.end();
    }
}

/// The frame of a video at `seconds`, decoded to w x h RGB; an error in words.
pub fn frame_at(path: &str, seconds: f64, bytes: usize) -> Result<Vec<u8>, String> {
    let r = output(
        Command::new("ffmpeg").args(["-v", "error", "-ss", &format!("{seconds:.4}"), "-i", path, "-frames:v", "1", "-vf"]).args([
            "scale=in_color_matrix=bt709:in_range=tv:flags=accurate_rnd+full_chroma_int,format=rgb24",
            "-f",
            "rawvideo",
            "-",
        ]),
        Duration::from_secs(120),
    )
    .map_err(|e| format!("could not be read ({e})"))?;
    if !r.status.success() || r.stdout.len() < bytes {
        return Err("could not be decoded".into());
    }
    let mut px = r.stdout;
    px.truncate(bytes);
    Ok(px)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_arguments_are_pythons() {
        let (cpu, pix) = video_args(60, 16, "medium", None, 16);
        assert_eq!((cpu.join(" ").as_str(), pix), ("-c:v libx264 -preset medium -crf 16 -g 30 -bf 2", "yuv420p"));
        let amd = Gpu { maker: "AMD", codec: "h264_amf", args: GPU_ENCODERS[1].2[0] };
        let (gpu, pix) = video_args(30, 16, "medium", Some(&amd), 18);
        assert_eq!(
            (gpu.join(" ").as_str(), pix),
            (
                "-c:v h264_amf -usage high_quality -quality quality -rc cqp -qp_i 18 -qp_p 18 -qp_b 18 -bf 2 -profile:v high -g 15 \
                 -color_primaries bt709 -color_trc bt709 -colorspace bt709 -color_range tv",
                "nv12"
            )
        );
        assert_eq!(describe(Some(&amd), 16, 18), "AMD graphics card (h264_amf, QP 18)");
        assert_eq!(describe(None, 16, 18), "CPU (x264, CRF 16)");
    }

    #[test]
    fn psnr_is_read_from_what_ffmpeg_says() {
        assert_eq!(average_psnr("x\n[Parsed_psnr_2 @ 0] PSNR y:41.2 u:44.1 v:43.9 average:42.01 min:40.1 max:45.0\n"), Some(42.01));
        assert_eq!(average_psnr("[psnr] PSNR y:inf u:inf v:inf average:inf min:inf max:inf"), Some(f64::INFINITY));
        assert_eq!(average_psnr("nothing"), None);
    }
}

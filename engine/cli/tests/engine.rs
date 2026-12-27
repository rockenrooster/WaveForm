//! waveform-engine.exe driven the way the desktop app drives it: as a child process, JSON over pipes (docs/UI_PLAN.md section 3).
//! Each test runs on a copy of the engine's files in a temp folder, with a synthetic song, so this folder's user.json and
//! looks.json are never touched. `cargo test --release -- --include-ignored`: a graphics card and ffmpeg are needed, so not in CI.

use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use serde_json::{Value, json};
use waveform_core::analysis::{SR, synth_song};
use waveform_image::file;

const EXE: &str = env!("CARGO_BIN_EXE_waveform-engine");

struct Engine {
    dir: PathBuf,
    root: PathBuf,
}

fn copy_folder(from: &Path, to: &Path) {
    std::fs::create_dir_all(to).unwrap();
    for e in std::fs::read_dir(from).unwrap().flatten() {
        let there = to.join(e.file_name());
        if e.file_type().unwrap().is_dir() { copy_folder(&e.path(), &there) } else { std::fs::copy(e.path(), there).map(|_| ()).unwrap() }
    }
}

/// The first seconds of the synthetic song (kicks every 0.5 s from 1.0 s, loud from 20 to 40 s) as a WAV file.
fn write_song(path: &Path, seconds: usize) {
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    waveform_media::write_wav(path, &synth_song()[..seconds * 2 * SR]).unwrap();
}

impl Engine {
    /// The engine's files in a folder of their own, with one song in its songs folder: Api Song, 52 s with a drop at 20 s.
    fn new(name: &str) -> Engine {
        let dir = std::env::temp_dir().join(format!("waveform-api-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let (here, root) = (Path::new(env!("CARGO_MANIFEST_DIR")).join("../.."), dir.join("engine"));
        for folder in ["shaders", "assets"] {
            copy_folder(&here.join(folder), &root.join(folder));
        }
        std::fs::copy(here.join("palettes.json"), root.join("palettes.json")).unwrap();
        let toml = std::fs::read_to_string(here.join("config.toml")).unwrap();
        let songs = root.join("songs");
        let line = |l: &str| if l.starts_with("songs_dir") { format!("songs_dir = '{}'", songs.display()) } else { l.to_owned() };
        std::fs::write(root.join("config.toml"), toml.lines().map(line).collect::<Vec<_>>().join("\n")).unwrap();
        write_song(&songs.join("Api Song.wav"), 56);
        Engine { dir, root }
    }

    fn song(&self) -> String {
        self.root.join("songs").join("Api Song.wav").to_string_lossy().into_owned()
    }

    fn path(&self, name: &str) -> String {
        self.dir.join(name).to_string_lossy().into_owned()
    }

    fn run(&self, args: &[&str], input: &str) -> (i32, Vec<Value>) {
        let mut child =
            Command::new(EXE).args(args).current_dir(&self.root).stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped()).spawn().unwrap();
        child.stdin.take().unwrap().write_all(input.as_bytes()).unwrap();
        let r = child.wait_with_output().unwrap();
        let read = |l: &str| serde_json::from_str(l).unwrap_or_else(|e| panic!("not JSON ({e}): {l}\n{}", String::from_utf8_lossy(&r.stderr)));
        let lines = String::from_utf8(r.stdout).unwrap().lines().filter(|l| !l.trim().is_empty()).map(read).collect();
        (r.status.code().unwrap(), lines)
    }

    fn call(&self, cmd: &str, req: Value) -> (i32, Vec<Value>) {
        self.run(&["api", cmd], &if req.is_null() { String::new() } else { req.to_string() })
    }

    /// The one answer of a command that works.
    fn ok(&self, cmd: &str, req: Value) -> Value {
        let (code, mut out) = self.call(cmd, req);
        assert!(code == 0 && out.len() == 1, "{cmd}: exit {code} {out:?}");
        out.remove(0)
    }

    /// What a refused request is told.
    fn refused(&self, cmd: &str, req: Value) -> String {
        let (code, out) = self.call(cmd, req.clone());
        assert!(code == 2 && out.len() == 1 && out[0]["event"] == "error", "{cmd} {req}: exit {code} {out:?}");
        out[0]["message"].as_str().unwrap().to_owned()
    }

    fn user(&self) -> Value {
        serde_json::from_str(&std::fs::read_to_string(self.root.join("user.json")).unwrap()).unwrap()
    }

    fn listed(&self, title: &str) -> Value {
        self.ok("info", Value::Null)["songs"].as_array().unwrap().iter().find(|s| s["title"] == title).unwrap().clone()
    }

    /// The song's pictures at 320x180, all of which must be made.
    fn stills(&self, items: Value) {
        let (code, out) = self.call("still", json!({"song": self.song(), "width": 320, "height": 180, "items": items}));
        assert!(code == 0 && out.iter().all(|o| o["path"].is_string()), "{out:?}");
    }
}

impl Drop for Engine {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.dir);
    }
}

/// The mean difference of two pictures of one size (0..255) where `keep` says.
fn apart(a: &str, b: &str, keep: impl Fn(usize, usize) -> bool) -> f64 {
    let (a, b) = (file::open(Path::new(a)).unwrap(), file::open(Path::new(b)).unwrap());
    let here: Vec<f64> = (0..a.px.len()).filter(|i| keep(i / 3 % a.w, i / 3 / a.w)).map(|i| (f64::from(a.px[i]) - f64::from(b.px[i])).abs()).collect();
    here.iter().sum::<f64>() / here.len() as f64
}

fn of<'a>(out: &'a [Value], event: &str) -> Vec<&'a Value> {
    out.iter().filter(|o| o["event"] == event).collect()
}

fn file_name(v: &Value) -> String {
    Path::new(v.as_str().unwrap()).file_name().unwrap().to_string_lossy().into_owned()
}

fn probe(video: &str, stream: &str, entries: &str) -> Value {
    let entries = format!("stream={entries}");
    let args = ["-v", "error", "-select_streams", stream, "-show_entries", &entries, "-of", "json", video];
    let r = Command::new("ffprobe").args(args).output().unwrap();
    serde_json::from_slice::<Value>(&r.stdout).unwrap()["streams"][0].clone()
}

#[test]
#[ignore = "needs a graphics card and ffmpeg"]
fn info_and_settings() {
    let e = Engine::new("settings");
    // the same song as an MP3 beside it: one song, read from the WAV (listed twice, it was made twice, both from the MP3)
    let mp3 = Command::new("ffmpeg").args(["-v", "error", "-i", &e.song()]).arg(e.root.join("songs").join("Api Song.mp3")).status();
    assert!(mp3.unwrap().success());
    let i = e.ok("info", Value::Null);
    let songs = i["songs"].as_array().unwrap();
    assert!(songs.len() == 1 && songs[0]["seconds"].as_f64().unwrap() > 0.0 && i["problems"] == json!([]), "{i}");
    assert_eq!(file_name(&songs[0]["file"]), "Api Song.wav");
    let keys = |v: &Value| v.as_object().unwrap().keys().cloned().collect::<Vec<_>>();
    assert_eq!(keys(&i["estimate"]), keys(&i["qualities"]));
    // a logo with an equalizer printed round its name can play it, song by song: WaveForm's badge has none
    assert_eq!(i["badge_has_equalizer"], false);
    assert!(e.refused("render", json!({"songs": ["No Such Song"]})).contains("No Such Song"));
    e.refused("settings", json!({"react": {"camera": 9}}));
    e.refused("no such command", json!({}));
    assert!(e.refused("settings", json!({"look": {"lyrics_style": "halo"}})).contains("one of"));

    // the size estimate grows with the graphics card's encoder (config.toml gpu_size), and the choice is saved and checked
    e.refused("settings", json!({"video": {"encoder": "fast"}}));
    assert_eq!(e.ok("settings", json!({"video": {"encoder": "gpu"}}))["settings"]["video"]["encoder"], "gpu");
    let bigger = e.ok("info", Value::Null)["estimate"].clone();
    e.ok("settings", json!({}));
    let i = e.ok("info", Value::Null);
    assert_eq!(i["settings"]["video"]["encoder"], "cpu");
    assert!(keys(&bigger).iter().all(|q| bigger[q]["mb_per_s"].as_f64() > i["estimate"][q]["mb_per_s"].as_f64()));
    let gpu = &e.ok("encoders", json!({}))["gpu"];
    assert!(gpu.is_null() || ["NVIDIA", "AMD", "Intel"].iter().any(|m| gpu["maker"] == *m), "{gpu}");

    // a chosen value stays chosen; moved back to config.toml's, it is let go; a quality that no longer exists is let go
    e.ok("settings", json!({"video": {"quality": "draft"}}));
    assert_eq!(e.user()["video"], json!({"quality": "draft"}));
    e.ok("settings", json!({"video": {"quality": i["quality"]}}));
    assert_eq!(e.user().get("video"), None, "moving back to the default did not let go");
    e.ok("settings", json!({"video": {"quality": "gone_in_an_update"}}));
    assert_eq!(e.user().get("video"), None);

    // the colours of the middle: a badge in each look's colours unless switched off, the cover only when switched on
    let recolor = |set: Value| {
        let look = e.ok("settings", set)["settings"]["look"].clone();
        (look["badge_recolor"].clone(), look["cover_recolor"].clone())
    };
    assert_eq!(recolor(json!({})), (json!(true), json!(false)));
    assert_eq!(recolor(json!({"look": {"badge_recolor": false, "cover_recolor": true}})), (json!(false), json!(true)));
    assert!(e.refused("settings", json!({"look": {"cover_recolor": "yes"}})).contains("true or false"));
    let look = e.ok("settings", json!({"look": {"lyrics_room": false, "lyrics_style": "cinema"}}))["settings"]["look"].clone();
    assert_eq!((&look["lyrics_room"], &look["lyrics_style"]), (&json!(false), &json!("cinema")));

    // songs added from anywhere are listed beside the songs folder's and only read; one in the videos folder is left out (its
    // video would be written over it); a songs folder that does not exist is then no problem
    let (elsewhere, inside) = (e.path("Elsewhere Song.wav"), e.path("out/In Videos.wav"));
    write_song(Path::new(&elsewhere), 2);
    write_song(Path::new(&inside), 2);
    let gone = e.path("no such folder");
    e.ok("settings", json!({"songs_dir": gone, "output_dir": e.path("out"), "added_songs": [elsewhere, inside, e.path("gone.wav")]}));
    let i = e.ok("info", Value::Null);
    let titles: Vec<(&Value, &Value)> = i["songs"].as_array().unwrap().iter().map(|s| (&s["title"], &s["added"])).collect();
    assert!(titles == [(&json!("Elsewhere Song"), &json!(true))] && i["problems"] == json!([]), "{titles:?} {}", i["problems"]);
    e.refused("settings", json!({"added_songs": "not a list"}));
    e.refused("settings", json!({"songs_dir": e.path("out"), "output_dir": e.path("out/videos")}));
    // two songs of one name from two folders are two songs: the second is called by its folder too, everything of it is kept under
    // that name, and it keeps it when the first is taken off the list; the same song again (as long) stays one song
    let [a, b, c] = ["A", "B", "C"].map(|album| e.path(&format!("{album}/01 Intro.wav")));
    for (path, seconds) in [(&a, 4), (&b, 8), (&c, 4)] {
        write_song(Path::new(path), seconds);
    }
    let listed = |added: Value| -> Vec<String> {
        e.ok("settings", json!({"songs_dir": "", "added_songs": added, "output_dir": e.path("out")}));
        e.ok("info", Value::Null)["songs"].as_array().unwrap().iter().map(|s| s["title"].as_str().unwrap().to_owned()).collect()
    };
    assert_eq!(listed(json!([a])), ["01 Intro"]);
    assert_eq!(listed(json!([a, b, c])), ["01 Intro", "01 Intro - B"]);
    e.ok("drops", json!({"song": "01 Intro - B", "drops": [3.0]}));
    assert_eq!(listed(json!([b])), ["01 Intro - B"]);
    assert_eq!((e.user()["drops"].clone(), e.listed("01 Intro - B")["drops"].clone()), (json!({"01 Intro - B": [3.0]}), json!([3.0])));
    e.ok("drops", json!({"song": "01 Intro - B", "drops": null}));
    // cleared in the app: no folder and no songs is an empty list, not a problem
    e.ok("settings", json!({"songs_dir": "", "added_songs": [], "output_dir": e.path("out")}));
    let i = e.ok("info", Value::Null);
    assert!(i["songs_dir"] == "" && i["songs"] == json!([]) && i["problems"] == json!([]), "{i}");

    // damaged settings are said, and put aside by the next save, not lost
    std::fs::write(e.root.join("user.json"), "{broken").unwrap();
    assert!(e.refused("info", Value::Null).contains("user.json"));
    e.ok("settings", json!({"react": {"camera": 0.5}}));
    let aside = std::fs::read_dir(&e.root).unwrap().flatten().filter(|f| f.file_name().to_string_lossy().starts_with("user.damaged-")).count();
    assert_eq!((aside, e.user()), (1, json!({"react": {"camera": 0.5}})));
}

/// A render's events, its video and its sidecar; made again it goes beside the first, never over it.
#[test]
#[ignore = "needs a graphics card and ffmpeg"]
fn a_render() {
    let e = Engine::new("render");
    write_song(&e.dir.join("songs").join("Test & Song (x).wav"), 26); // awkward characters on purpose
    let named = Command::new("ffmpeg")
        .args(["-v", "error", "-i"])
        .arg(e.dir.join("songs").join("Test & Song (x).wav"))
        .args(["-metadata", "title=A \"Name\" = its own", "-metadata", "artist=Nobody", "-metadata", "comment=private"])
        .arg(e.path("songs/Test & Song (x).flac"))
        .status();
    assert!(named.unwrap().success());
    std::fs::remove_file(e.path("songs/Test & Song (x).wav")).unwrap();
    let settings =
        |encoder: &str| json!({"songs_dir": e.path("songs"), "output_dir": e.path("out"), "timing": {"drops": false}, "video": {"encoder": encoder}});
    e.ok("settings", json!({"title": {"artist": ""}})); // (the channel's own name is set in this folder's config.toml)
    let job = |encoder: &str| json!({"songs": "all", "look": "default_v3", "quality": "draft", "settings": settings(encoder)});
    let render = |encoder: &str| {
        let (code, out) = e.call("render", job(encoder));
        assert_eq!(code, 0, "{out:?}");
        out
    };
    let out = render("cpu");
    assert_eq!((&out[0]["event"], &out[out.len() - 1]["event"], &out[out.len() - 1]["rendered"]), (&json!("plan"), &json!("end"), &json!(1)));
    assert_eq!(of(&out, "look")[0]["drops"], json!([]), "drops were found with drop finding off");
    let progress = of(&out, "progress");
    let last = progress[progress.len() - 1];
    assert!(progress.len() > 2 && last["frame"] == last["frames"], "{last}");
    let first = e.path("out/Test & Song (x).mp4");
    assert_eq!(of(&out, "done")[0]["path"], json!(e.dir.join("out").join("Test & Song (x).mp4")));
    let v = probe(&first, "v:0", "codec_name,profile,width,height,pix_fmt,r_frame_rate,nb_frames,color_range,color_space,color_transfer,color_primaries");
    let shown = json!({"codec_name": "h264", "profile": "High", "width": 1280, "height": 720, "pix_fmt": "yuv420p", "color_range": "tv",
        "color_space": "bt709", "color_transfer": "bt709", "color_primaries": "bt709", "r_frame_rate": "30/1", "nb_frames": last["frames"].to_string()});
    assert_eq!(v, shown);
    assert_eq!(probe(&first, "a:0", "codec_name,channels"), json!({"codec_name": "aac", "channels": 2}));
    // the video has the song's own names, from its tags, and nothing else of them
    let mut tags = waveform_media::tags(&first);
    tags.retain(|k, _| ["title", "artist", "comment"].contains(&k.as_str()));
    assert_eq!(tags.into_iter().collect::<Vec<_>>(), [("artist".to_owned(), "Nobody".to_owned()), ("title".to_owned(), "A \"Name\" = its own".to_owned())]);
    let side: Value = serde_json::from_str(&std::fs::read_to_string(e.path("out/Test & Song (x).look.json")).unwrap()).unwrap();
    assert_eq!((&side["main"], &side["drop"], &side["quality"], &side["drops"]), (&json!("default_v3"), &Value::Null, &json!("draft"), &json!([])));
    assert_eq!((side["duration"].as_f64(), side["colors"].as_array().unwrap().len()), (Some(26.0), 5));
    let book: Value = serde_json::from_str(&std::fs::read_to_string(e.root.join("looks.json")).unwrap()).unwrap();
    assert_eq!((&book["Test & Song (x)"]["main"], &book["Test & Song (x)"]["seed"]), (&side["main"], &side["seed"]));

    let made_at = || std::fs::metadata(&first).unwrap().modified().unwrap();
    let before = made_at();
    let again: Vec<String> = ["cpu", "gpu"].iter().map(|encoder| file_name(&of(&render(encoder), "done")[0]["path"])).collect();
    assert_eq!(again, ["Test & Song (x) (Default v3).mp4", "Test & Song (x) (Default v3 2).mp4"]);
    assert_eq!(made_at(), before, "the video there was written over");
    // the graphics card's video comes out as the CPU's does, where a card here can encode
    let card = e.ok("encoders", json!({}))["gpu"].clone();
    let side: Value = serde_json::from_str(&std::fs::read_to_string(e.path("out/Test & Song (x) (Default v3 2).look.json")).unwrap()).unwrap();
    let maker = card["maker"].as_str().map_or("CPU".to_owned(), |m| format!("{m} graphics card"));
    assert!(side["encoder"].as_str().unwrap().starts_with(&maker), "{} here, encoded by {}", maker, side["encoder"]);
    assert_eq!(
        probe(&e.path("out/Test & Song (x) (Default v3 2).mp4"), "v:0", "codec_name,profile,width,height,pix_fmt,nb_frames,color_range,color_space"),
        json!({"codec_name": "h264", "profile": "High", "width": 1280, "height": 720, "pix_fmt": "yuv420p", "color_range": "tv", "color_space": "bt709",
               "nb_frames": last["frames"].to_string()})
    );
    let left = std::fs::read_dir(e.dir.join("out")).unwrap().flatten().filter(|f| f.file_name().to_string_lossy().contains(".part")).count();
    assert_eq!(left, 0, "a temp file left behind");
}

/// Paused between two frames, a render does nothing until it is told to go on; then the video is whole, and the pause is no time it took.
#[test]
#[ignore = "needs a graphics card and ffmpeg"]
fn a_render_can_be_paused() {
    let e = Engine::new("paused");
    let job = json!({"songs": "all", "look": "ocean", "quality": "draft", "settings": {"output_dir": e.path("held"), "timing": {"drops": false}}});
    let mut child =
        Command::new(EXE).args(["api", "render"]).current_dir(&e.root).stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::null()).spawn().unwrap();
    let mut to = child.stdin.take().unwrap();
    let (tx, rx) = std::sync::mpsc::channel::<Value>();
    let out = child.stdout.take().unwrap();
    std::thread::spawn(move || {
        std::io::BufRead::lines(std::io::BufReader::new(out)).map_while(Result::ok).all(|l| tx.send(serde_json::from_str(&l).unwrap()).is_ok())
    });
    let next = || rx.recv_timeout(std::time::Duration::from_secs(60)).expect("the render says nothing");
    let until = |event: &str| std::iter::repeat_with(next).find(|v| v["event"] == event).unwrap();
    writeln!(to, "{job}").unwrap();
    until("progress");
    writeln!(to, "{}", json!({"pause": true})).unwrap();
    until("paused");
    let quiet = rx.recv_timeout(std::time::Duration::from_secs(3));
    assert!(quiet.is_err(), "it goes on while paused: {quiet:?}");
    writeln!(to, "{}", json!({"pause": false})).unwrap();
    until("resumed");
    let started = std::time::Instant::now();
    let mut frames = Value::Null;
    let done = std::iter::repeat_with(next)
        .inspect(|v| {
            if v["event"] == "progress" {
                frames = v["frames"].clone()
            }
        })
        .find(|v| v["event"] == "done")
        .unwrap();
    drop(to);
    assert!(child.wait().unwrap().success());
    assert_eq!(probe(done["path"].as_str().unwrap(), "v:0", "nb_frames")["nb_frames"], json!(frames.to_string()));
    // (from the start of the picture to its end without the 3 s: the part after the pause, and a little before it)
    let (took, after) = (done["seconds"].as_f64().unwrap(), started.elapsed().as_secs_f64());
    eprintln!("took {took:.1} s as said, {after:.1} s after the pause");
    assert!(took > 0.3 * after, "{took} {after}");
}

/// The live preview (api live): it says what it knows of the song, draws the moment it is asked for, the very picture a still of it has, goes over to
/// another look, says what is wrong and goes on; of moments that wait, the last is drawn.
#[test]
#[ignore = "needs a graphics card"]
fn the_live_picture_is_the_still() {
    use std::io::{BufRead, BufReader, Read};
    let e = Engine::new("live");
    let item = |look: &str, at: f64, name: &str| json!({"look": look, "at": at, "seed": 0.42, "out": e.path(name)});
    e.stills(json!([item("emblem", 21.5, "a.png"), item("emblem", 30.0, "b.png"), item("skyline", 30.0, "c.png")]));
    let mut child =
        Command::new(EXE).args(["api", "live"]).current_dir(&e.root).stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::null()).spawn().unwrap();
    let (mut to, mut from) = (child.stdin.take().unwrap(), BufReader::new(child.stdout.take().unwrap()));
    let mut answer = || {
        let mut line = String::new();
        from.read_line(&mut line).unwrap();
        let head: Value = serde_json::from_str(&line).unwrap_or_else(|x| panic!("not JSON ({x}): {line:?}"));
        let mut px = vec![0u8; head["bytes"].as_u64().unwrap_or(0) as usize];
        from.read_exact(&mut px).unwrap();
        (head, px)
    };
    let show = |look: &str| json!({"song": e.song(), "look": look, "seed": 0.42, "width": 320, "height": 180, "samples": 2});
    let still = |name: &str| file::open(Path::new(&e.path(name))).unwrap().to_rgb().px;
    writeln!(to, "{}", json!({"t": 1.0})).unwrap();
    assert!(answer().0["message"].as_str().unwrap().contains("show first"));
    writeln!(to, "{}", show("emblem")).unwrap();
    let ready = answer().0;
    assert_eq!((&ready["event"], &ready["look"]), (&json!("ready"), &json!("emblem")));
    assert!(
        (ready["seconds"].as_f64().unwrap() - 54.0).abs() < 3.0 && ready["drops"][0][1] == true && (ready["drops"][0][0].as_f64().unwrap() - 20.0).abs() < 0.3,
        "{ready}"
    );
    assert!((20.0..30.0).contains(&ready["moments"]["drop"].as_f64().unwrap()), "{ready}");
    writeln!(to, "{}", json!({"t": 21.5})).unwrap();
    let (head, px) = answer();
    assert!(head["event"] == "frame" && head["t"] == 21.5 && px == still("a.png"), "{head}");
    // three asked for at once: the last is drawn, whatever became of the others
    write!(to, "{}\n{}\n{}\n", json!({"t": 1}), json!({"t": 2}), json!({"t": 30})).unwrap();
    let last = std::iter::repeat_with(&mut answer).find(|a| a.0["t"] == 30).unwrap();
    assert!(last.1 == still("b.png"));
    writeln!(to, "{}", show("no such look")).unwrap();
    assert!(answer().0["message"].as_str().unwrap().contains("no visual"));
    writeln!(to, "{}", show("skyline")).unwrap();
    assert_eq!(answer().0["look"], "skyline");
    writeln!(to, "{}", json!({"t": 30.0})).unwrap();
    assert!(answer().1 == still("c.png"));
    let began = std::time::Instant::now();
    for k in 0..60 {
        writeln!(to, "{}", json!({"t": 30.0 + f64::from(k) / 60.0})).unwrap();
        assert_eq!(answer().1.len(), 320 * 180 * 3);
    }
    eprintln!("60 live pictures in {:.0} ms", began.elapsed().as_secs_f64() * 1000.0);
    drop(to);
    assert!(child.wait().unwrap().success());
}

/// Stereo is off unless it is switched on: then the half of the picture on the side a sound is on answers it more, and the light leans there.
#[test]
#[ignore = "needs a graphics card"]
fn stereo_is_a_switch() {
    let e = Engine::new("stereo");
    let mut pcm = synth_song()[..40 * 2 * SR].to_vec();
    for (i, s) in pcm.chunks_exact_mut(2).enumerate() {
        let t = i as f64 / SR as f64;
        let tone = 0.35 * (1..6).map(|k| (std::f64::consts::TAU * 440.0 * f64::from(k) * t).sin() / f64::from(k)).sum::<f64>();
        s[usize::from(t < 28.0)] += tone as f32; // on the right, then on the left
    }
    waveform_media::write_wav(Path::new(&e.song()), &pcm).unwrap();
    pcm.chunks_exact_mut(2).for_each(|s| s.swap(0, 1));
    let swapped = e.root.join("songs").join("Swapped.wav");
    waveform_media::write_wav(&swapped, &pcm).unwrap();
    let pictures = |song: String, tag: &str| {
        let items = json!([{"look": "skyline", "at": 26.0, "out": e.path(&format!("{tag}1.png"))}, {"look": "skyline", "at": 36.0, "out": e.path(&format!("{tag}2.png"))}]);
        let (code, out) = e.call("still", json!({"song": song, "width": 320, "height": 180, "items": items}));
        assert!(code == 0 && out.iter().all(|o| o["path"].is_string()), "{out:?}");
        [1, 2].map(|n| file::open(Path::new(&e.path(&format!("{tag}{n}.png")))).unwrap().to_rgb())
    };
    let songs = [e.song(), swapped.to_string_lossy().into_owned()];
    let off = [pictures(songs[0].clone(), "off a"), pictures(songs[1].clone(), "off b")];
    assert!((0..2).all(|k| off[0][k].px == off[1][k].px), "off: the picture does not say which channel is which");
    assert_eq!(e.ok("info", Value::Null)["settings"]["react"]["stereo"], false);
    e.ok("settings", json!({"react": {"stereo": true}}));
    let on = [pictures(songs[0].clone(), "on a"), pictures(songs[1].clone(), "on b")];
    // the light of the right half over the left one's
    let leans = |img: &waveform_image::pil::Img| {
        let half = |right: bool| (0..img.px.len()).filter(|i| ((i / 3 % img.w) >= img.w / 2) == right).map(|i| f64::from(img.px[i])).sum::<f64>();
        half(true) / half(false)
    };
    let to = |s: usize, k: usize| leans(&on[s][k]) / leans(&off[s][k]);
    eprintln!("to the right, on against off: {:.3} then {:.3}; the channels swapped: {:.3} then {:.3}", to(0, 0), to(0, 1), to(1, 0), to(1, 1));
    assert!(to(0, 0) > 1.05 && to(0, 1) < 0.95 && to(1, 0) < 0.95 && to(1, 1) > 1.05);
}

/// A picture is the video: with the same look and seed, the still and the render have the same ring and the same picture.
#[test]
#[ignore = "needs a graphics card and ffmpeg"]
fn a_picture_is_its_video() {
    let e = Engine::new("seen");
    let info = e.ok("info", Value::Null);
    let job = |seed: Value| json!({"songs": "all", "look": "clouds", "seed": seed, "quality": "draft", "settings": {"output_dir": e.path("seen")}});
    let (code, out) = e.call("render", job(json!(0.8123)));
    assert_eq!(code, 0, "{out:?}");
    let (look, video) = (of(&out, "look")[0]["look"].clone(), of(&out, "done")[0]["path"].as_str().unwrap().to_owned());
    let clouds = info["visuals"].as_array().unwrap().iter().find(|v| v["id"] == "clouds").unwrap();
    let named = |r: &Value| json!(format!("circle_{}", r.as_str().unwrap()));
    let other = clouds["rings"].as_array().unwrap().iter().find(|r| named(r) != look["circle"]).unwrap(); // another ring of the look
    let item = |seed: f64, name: &str| json!({"look": "clouds", "at": 21.5, "seed": seed, "out": e.path(name)});
    let mut kept = item(0.8123, "kept.png");
    kept["ring"] = named(other);
    let items = json!([item(0.8123, "same.png"), item(0.2, "another.png"), kept]);
    let (code, out) = e.call("still", json!({"song": e.song(), "width": 1280, "height": 720, "samples": 1, "items": items}));
    assert!(
        code == 0 && look["seed"] == 0.8123 && out[0]["seed"] == 0.8123 && look["circle"] == named(&out[0]["ring"]) && &out[2]["ring"] == other,
        "{look} {out:?}"
    );
    let shown = waveform_media::encode::frame_at(&video, 21.5, 1280 * 720 * 3).unwrap();
    file::save(Path::new(&e.path("video.png")), &waveform_image::pil::Img { w: 1280, h: 720, c: 3, px: shown }).unwrap();
    let off = |name: &str| apart(&e.path(name), &e.path("video.png"), |_, _| true);
    let ring = |name: &str| apart(&e.path(name), &e.path("video.png"), |x, y| (460..820).contains(&x) && (130..390).contains(&y)); // a small part of it
    let (same, another) = (off("same.png"), off("another.png"));
    eprintln!(
        "a still against its video's frame, of 255: {same:.2}, another seed {another:.2}; round the badge {:.2}, another ring {:.2}",
        ring("same.png"),
        ring("kept.png")
    );
    assert!(same < 5.0 && another > 3.0 * same && ring("kept.png") > 1.1 * ring("same.png"), "{same} {another}"); // encoded: never quite the same
    assert!(e.refused("render", job(json!(2))).contains("seed"));
}

#[test]
#[ignore = "needs a graphics card and ffmpeg"]
fn pictures_alone_and_in_the_apps_lane() {
    let e = Engine::new("stills");
    let one = e.ok("still", json!({"song": e.song(), "look": "default_v2", "at": 21, "width": 480, "height": 270, "out": e.path("v2.png")}));
    assert_eq!((&one["look"], &one["at"]), (&json!("default_v2"), &json!("21")));
    assert!(std::fs::metadata(e.path("v2.png")).unwrap().len() > 5000);
    let looks = |out: &[Value]| out.iter().map(|o| (o["look"].as_str().unwrap().to_owned(), o["path"].is_string())).collect::<Vec<_>>();
    let items = json!([{"look": "emblem", "at": "calm", "out": e.path("a.jpg")}, {"look": "no_such_visual", "at": "drop", "out": e.path("b.jpg")},
                       {"look": "default_v3", "at": "drop", "out": e.path("c.jpg")}]);
    let (code, out) = e.call("still", json!({"song": e.song(), "width": 320, "height": 180, "items": items}));
    let want = [("emblem".to_owned(), true), ("no_such_visual".to_owned(), false), ("default_v3".to_owned(), true)];
    assert!(code == 0 && looks(&out) == want, "{out:?}");

    // requests one a line to one process, each closed by {"event": "batch"}; the same pictures as still makes them, a request that
    // fails says so and the next is answered; the end of stdin ends it
    let ask = |items: Value| json!({"song": e.song(), "width": 320, "height": 180, "items": items});
    let lane = [
        ask(json!([{"look": "emblem", "at": "calm", "out": e.path("s1.jpg")}, {"look": "no_such_visual", "at": "drop", "out": e.path("s2.jpg")}])),
        json!({"song": e.path("no such song.wav"), "items": [{"look": "emblem", "at": "drop", "out": e.path("s3.jpg")}]}),
        ask(json!([{"look": "default_v3", "at": "drop", "out": e.path("s4.jpg")}])),
    ];
    let (code, out) = e.run(&["api", "stills"], &(lane.map(|l| l.to_string()).join("\n") + "\nnot json\n"));
    let answers: Vec<&[Value]> = out.split(|o| o["event"] == "batch").collect();
    assert!(code == 0 && answers.len() == 5 && answers[4].is_empty(), "{out:?}");
    assert_eq!((looks(answers[0]), looks(answers[2])), (want[..2].to_vec(), want[2..].to_vec()));
    assert!([1, 3].iter().all(|k| answers[*k].len() == 1 && answers[*k][0]["event"] == "error"), "{out:?}");
    let same = |a: &str, b: &str| std::fs::read(e.path(a)).unwrap() == std::fs::read(e.path(b)).unwrap();
    assert!(same("s1.jpg", "a.jpg") && same("s4.jpg", "c.jpg"), "the lane drew another picture than still");

    // a look's own ring (the app's Ring row): refused when not a style's name, saved and listed; its pictures draw it when no ring
    // is asked for, as one asked for with that ring does; let go, the look's first again
    let info = e.ok("info", Value::Null);
    let ringed = info["visuals"].as_array().unwrap().iter().find(|v| v["rings"].as_array().unwrap().len() > 1).unwrap();
    let (look, rings) = (ringed["id"].as_str().unwrap(), ringed["rings"].as_array().unwrap());
    let style = &rings[rings.len() - 1];
    assert!(e.refused("settings", json!({"look": {"rings": {look: 3}}})).contains("ring style"));
    assert_eq!(e.ok("settings", json!({"look": {"rings": {look: style}}}))["settings"]["look"]["rings"], json!({look: style}));
    let draw = |name: &str, ring: Option<&Value>| {
        let mut req = ask(json!([{"look": look, "at": "drop", "out": e.path(name)}]));
        if let Some(r) = ring {
            req["ring"] = r.clone();
        }
        assert!(e.ok("still", req)["path"].is_string());
    };
    draw("own.png", None);
    draw("asked.png", Some(style));
    e.ok("settings", json!({}));
    draw("first.png", None);
    assert!(same("own.png", "asked.png") && !same("own.png", "first.png"), "{look}'s own ring ({style}) was not drawn");

    // every song's cover, made once from this very file
    let covers = json!({"out_dir": e.path("covers"), "size": 120});
    let (code, out) = e.call("covers", covers.clone());
    assert!(code == 0 && out[0]["title"] == "Api Song" && out[1] == json!({"event": "end", "count": 1}), "{out:?}");
    let picture = e.path("covers/Api Song.jpg");
    let small = file::open(Path::new(&picture)).unwrap();
    let made = std::fs::metadata(&picture).unwrap().modified().unwrap();
    e.call("covers", covers);
    assert_eq!((small.w, small.h, std::fs::metadata(&picture).unwrap().modified().unwrap()), (120, 120, made));
}

#[test]
#[ignore = "needs a graphics card and ffmpeg"]
fn drops_by_ear_and_as_found() {
    let e = Engine::new("drops");
    let song = "Api Song";
    let read = || e.ok("timeline", json!({"song": song, "points": 400}));
    let tl = read();
    let level: Vec<f64> = tl["level"].as_array().unwrap().iter().map(|v| v.as_f64().unwrap()).collect();
    assert!(level.len() == 400 && level.iter().copied().fold(0.0, f64::max) == 1.0 && !tl["hits"].as_array().unwrap().is_empty());
    // the finder's drops as the editor shows them, each with how sure it is, and the latest moment a drop can start
    let found = tl["found"].as_array().unwrap().clone();
    let sure = |f: &Value| (f["confidence"] == "strong" && f.get("reason").is_none()) || (f["confidence"] == "check" && f["reason"].is_string());
    assert!(!found.is_empty() && found.iter().all(|f| sure(f) && f["end"].as_u64() > f["tick"].as_u64()), "{found:?}");
    let last = tl["last"].as_f64().unwrap();
    assert!(last < tl["seconds"].as_f64().unwrap() - 1.9);

    let put = |drops: Value| e.ok("drops", json!({"song": song, "drops": drops}));
    let d = put(json!([30.5, "45 soft", 31.234]));
    assert_eq!((&d["pinned"], &d["source"]), (&json!([30.5, 31.234, "45.00 soft"]), &json!("app")));
    e.ok("settings", json!({"react": {"camera": 0.9}}));
    assert_eq!(e.user()["drops"][song], json!([30.5, 31.234, "45.00 soft"]), "settings dropped the drops");
    let mine = e.user(); // songs pinned to a look, by hand in that file
    let write = |user: &Value| std::fs::write(e.root.join("user.json"), user.to_string()).unwrap();
    let mut pinned = mine.clone();
    pinned["look"]["pin"] = json!({song: "ocean"});
    write(&pinned);
    e.ok("settings", json!({"look": {"circle": false}}));
    assert_eq!(e.user()["look"], json!({"circle": false, "pin": {song: "ocean"}}), "settings dropped the pins");
    write(&mine);
    let no = |drops: Value| e.refused("drops", json!({"song": song, "drops": drops}));
    assert!(no(json!([99999])).contains("outside") && no(json!([0.0004])).contains("outside"), "no millisecond at all is refused");
    assert_eq!(put(json!([0.001, "30.0834 soft"]))["pinned"], json!([0.001, "30.083 soft"]), "the first tick takes a drop");
    assert!(no(json!([last + 0.5])).contains("after the music ends"));
    assert_eq!(put(json!([last]))["pinned"], json!([last]), "its very end is kept");
    let tl = read();
    assert!(tl["pinned"] == json!([last]) && tl["source"] == "app" && tl["found"].as_array().unwrap().iter().all(|f| f["confidence"].is_string()));
    assert_ne!(put(Value::Null)["source"], "app");

    // They're right (docs/AUDIO_TIMING_REVIEW.md 3): the finder's list saved as the editor saves it, with the snapshot of its
    // ticks; a fresh process reads both back, from a cold cache too. A settings save keeps the snapshot; a list saved without one,
    // or for a song file that has changed since its timeline was read, keeps none.
    let tl = read();
    let entries: Vec<Value> =
        found.iter().map(|f| if f["main"] == true { f["t"].clone() } else { json!(format!("{:.3} soft", f["t"].as_f64().unwrap())) }).collect();
    let kept: Value = found.iter().map(|f| json!({"t": f["t"], "tick": f["tick"], "end": f["end"], "next": f["next"]})).collect();
    assert!(tl["file"].is_string() && tl["kept"].is_null());
    let save = |more: Value| {
        let mut req = json!({"song": song, "drops": entries});
        req.as_object_mut().unwrap().extend(more.as_object().unwrap().clone());
        e.ok("drops", req)["kept"].clone()
    };
    assert_eq!(save(json!({"kept": kept, "file": tl["file"]})), kept);
    e.ok("settings", json!({"react": {"camera": 0.8}}));
    assert_eq!(e.user()["found_drops"][song]["drops"], kept, "a settings save let the snapshot go");
    std::fs::remove_dir_all(e.root.join(".cache")).unwrap(); // a cold cache
    let tl = read();
    assert!(tl["kept"] == kept && tl["source"] == "app" && tl["pinned"].as_array().unwrap().len() == entries.len());
    assert!(save(json!({"kept": kept, "file": "1:2"})).is_null() && e.user().get("found_drops").is_none(), "another file's ticks");
    assert_eq!(save(json!({"kept": kept})), kept, "the file as it is now");
    assert!(save(json!({})).is_null(), "an edit by hand: none kept");
    put(Value::Null);
    assert!(e.user().get("found_drops").is_none(), "forgetting the list forgets its snapshot");

    // written by hand in config.toml as minutes and seconds ("0:20.5" was a drop at 0:00); what is no time is refused in words
    let toml = std::fs::read_to_string(e.root.join("config.toml")).unwrap();
    let write = |list: &str| std::fs::write(e.root.join("config.toml"), toml.replace("[drops]", &format!("[drops]\n\"{song}\" = {list}\n"))).unwrap();
    let still = |at: &str| json!({"song": e.song(), "look": "emblem", "at": at, "width": 160, "height": 90, "out": e.path("hand.png")});
    write("[\"0:30.5\", \"0:45 soft\"]");
    let (byhand, seconds) = (e.ok("timeline", json!({"song": song})), [30.5, 45.0]);
    assert_eq!((&byhand["pinned"], &byhand["source"]), (&json!(["0:30.5", "0:45 soft"]), &json!("config")));
    e.ok("still", still("drop"));
    let drops: Vec<Value> = std::fs::read_dir(e.root.join(".cache/analysis-rs"))
        .unwrap()
        .flatten()
        .filter(|d| d.path().is_dir())
        .flat_map(|d| std::fs::read_dir(d.path()).unwrap().flatten())
        .filter(|f| f.file_name().to_string_lossy().starts_with("drops-"))
        .map(|f| serde_json::from_slice::<Value>(&std::fs::read(f.path()).unwrap()).unwrap()["events"].clone())
        .collect();
    assert!(drops.iter().any(|d| d[0][0] == seconds[0] && d[0][2] == true && d[1][0] == seconds[1] && d[1][2] == false), "{drops:?}");
    write("[\"soon\"]");
    for said in [e.refused("still", still("drop")), e.refused("timeline", json!({"song": song}))] {
        assert!(said.contains(song) && said.contains("\"soon\" is not a drop"), "{said}");
    }
}

#[test]
#[ignore = "needs a graphics card and ffmpeg"]
fn a_songs_own_colours() {
    let e = Engine::new("colors");
    let song = "Api Song";
    let c = e.ok("colors", json!({"song": song}));
    assert!(c["cover"].as_array().unwrap().len() == 5 && c["emblem"][2].as_str().unwrap().starts_with('#'), "{c}");
    assert!(c["palettes"].as_object().unwrap().len() == 16 && c["colors"].is_null());
    let set = |v: Value| e.ok("colors", json!({"song": song, "set": v}))["colors"].clone();
    let own = json!({"from": "ember", "hue": 30, "vivid": 1.2, "stops": [null, null, "#FF0000", null, null]});
    assert_eq!(set(own.clone()), json!({"from": "ember", "hue": 30.0, "vivid": 1.2, "stops": [null, null, "#ff0000", null, null]}));
    e.ok("settings", json!({"react": {"camera": 0.9}}));
    assert_eq!(e.user()["colors"][song]["from"], "ember", "settings dropped the songs' own colours");
    // the badge's equalizer is the song's own choice in the same table (off unless chosen; true or false)
    let with = |v: Value| {
        let mut all = own.clone();
        all["equalizer"] = v;
        all
    };
    assert_eq!(set(with(json!(true)))["equalizer"], true);
    e.refused("colors", json!({"song": song, "set": with(json!("on"))}));
    // where the badge lies, too: round the look's own object, in the looks that say they have one
    let on_it = json!({"wrap": true});
    assert_eq!(set(on_it.clone()), on_it);
    e.refused("colors", json!({"song": song, "set": {"wrap": 1}}));
    let looks = e.ok("info", json!({}))["visuals"].clone();
    let lays = |id: &str| looks.as_array().unwrap().iter().find(|v| v["id"] == id).unwrap()["wrap"].clone();
    assert_eq!([lays("eclipse"), lays("emblem"), lays("saturn")], [json!(true), json!(false), json!(false)]);
    assert!(set(own).get("equalizer").is_none());
    assert_eq!(e.listed(song)["colors"]["hue"], 30.0);
    let (a, b) = (e.path("own.png"), e.path("none.png"));
    e.stills(json!([{"look": "default_v3", "at": "drop", "out": a}, {"look": "default_v3", "at": "drop", "out": b, "colors": null},
                    {"look": "aurora", "at": "drop", "out": e.path("world.png"), "colors": {"hue": -90}}]));
    assert!(apart(&a, &b, |_, _| true) > 2.0, "the song's own colours did not change its picture");
    // the middle of the Default looks for this song: its cover, in place of the badge
    e.stills(
        json!([{"look": "default_v3", "at": "calm", "out": a, "colors": null}, {"look": "default_v3", "at": "calm", "out": b, "colors": {"badge": "cover"}}]),
    );
    assert!(apart(&a, &b, |x, y| (130..190).contains(&x) && (60..120).contains(&y)) > 2.0, "the cover did not take the badge's place");
    assert_eq!(set(json!({"badge": "cover"})), json!({"badge": "cover"}));
    // how the song's picture reacts, in place of Settings': kept as given (even 1: Settings may say otherwise), and in its pictures
    assert_eq!(set(json!({"react": {"camera": 0.5, "flash": 0, "kick_light": 1}})), json!({"react": {"camera": 0.5, "kick_light": 1.0, "flash": 0.0}}));
    let all = |v: f64| json!({"react": {"camera": v, "kick_light": v, "flash": v}});
    e.stills(json!([{"look": "default_v3", "at": "drop", "out": a, "colors": all(0.0)}, {"look": "default_v3", "at": "drop", "out": b, "colors": all(2.0)}]));
    assert!(apart(&a, &b, |_, _| true) > 1.0, "the song's own reactions did not reach its picture");
    for bad in [
        json!({"hue": 400}),
        json!({"from": "no such palette"}),
        json!({"stops": ["#ff0000"]}),
        json!({"vivid": "high"}),
        json!({"glow": 1}),
        json!({"badge": ""}),
        json!({"react": {"camera": 3}}),
        json!({"react": {"zoom": 1}}),
        json!({"react": 1}),
        json!({"react": {"flash": true}}),
    ] {
        e.refused("colors", json!({"song": song, "set": bad}));
    }
    assert!(set(json!({"hue": 0, "vivid": 1})).is_null() && e.user().get("colors").is_none(), "what changes nothing is not kept");
}

#[test]
#[ignore = "needs a graphics card and ffmpeg"]
fn lyrics_given_timed_by_hand_and_forgotten() {
    let e = Engine::new("lyrics");
    let title = "Api Song";
    let ask = |more: Value| {
        let mut req = json!({"song": title});
        req.as_object_mut().unwrap().extend(more.as_object().unwrap().clone());
        req
    };
    let set = |more: Value| e.ok("lyrics", ask(more));
    let no = |more: Value| e.refused("lyrics", ask(more));
    let lyrics = |name: &str| e.root.join("lyrics").join(name);
    let (lrc, before) = (lyrics("Api Song.lrc"), lyrics("Api Song.before.lrc"));
    let checks = || e.listed(title)["lyrics_checks"].clone();
    assert_eq!((checks(), e.listed(title)["lyrics"].clone()), (json!(0), Value::Null));

    let l = set(json!({"text": "[Chorus]\nFirst line here\n\nSecond line"}));
    assert!(l["from"] == "app" && l["written"].as_str().unwrap().starts_with("[Chorus]") && l["timed"].is_null() && l["lines"] == json!([]), "{l}");
    // each choice of the song's own is kept by a settings save, refused when wrong, let go
    let kept = |key: &str| {
        e.ok("settings", json!({"react": {"camera": 0.9}}));
        e.user().get(key).cloned().unwrap_or(Value::Null)
    };
    assert_eq!((set(json!({"on": false}))["on"].clone(), kept("lyrics_off")), (json!(false), json!([title])));
    assert_eq!((set(json!({"style": "rise"}))["style"].clone(), kept("lyrics_styles")), (json!("rise"), json!({title: "rise"})));
    no(json!({"style": "halo"}));
    assert_eq!((set(json!({"style": null}))["style"].clone(), kept("lyrics_styles")), (Value::Null, Value::Null));
    assert_eq!((set(json!({"skip_parens": true}))["skip_parens"].clone(), kept("lyrics_no_parens")), (json!(true), json!([title])));
    assert_eq!((set(json!({"skip_parens": false}))["skip_parens"].clone(), kept("lyrics_no_parens")), (json!(false), Value::Null));
    assert_eq!((set(json!({"on": true}))["on"].clone(), kept("lyrics_off")), (json!(true), Value::Null));

    // timing by hand: a line kept without a time and a doubt survive; the written lyrics stay
    let mut hand = json!([{"t0": 10.0, "text": "First line here", "words": [10.0, 10.4, 10.9], "end": 11.6, "check": null},
                          {"t0": null, "text": "Second line", "words": [], "end": null, "check": "moved"}]);
    let l = set(json!({"timing": {"lines": hand}}));
    let lines = &l["timed_lines"];
    assert!(l["timed"] == "hand" && l["from"] == "app" && lyrics("Api Song.txt").is_file() && l["before"] == false && l["marked"] == true, "{l}");
    assert_eq!(
        (&lines[0]["words"], &lines[0]["end"], &lines[1]["t0"], &lines[1]["check"]),
        (&json!([10.0, 10.4, 10.9]), &json!(11.6), &Value::Null, &json!("moved"))
    );
    assert_eq!((&l["lines"], checks()), (&json!([[10.0, "First line here"]]), json!(1)));
    hand[1]["out"] = json!(true); // left out of the video: not to check
    let l = set(json!({"timing": {"lines": hand}}));
    assert_eq!((&l["timed_lines"][0]["out"], &l["timed_lines"][1]["out"], checks()), (&json!(false), &json!(true), json!(0)));
    no(json!({"timing": {"lines": [{"t0": 5, "text": "a"}, {"t0": 4, "text": "b"}]}})); // times that do not rise
    let l = set(json!({"forget_timing": true}));
    assert!(l["timed"].is_null() && l["written_lines"] == json!(["First line here", "Second line"]), "{l}");

    // over an LRC that was given: it is kept once, beside, and "forget_timing" brings it back
    let l = set(json!({"text": "[00:10.00]First line here\n[00:14.50]Second line\n"}));
    assert!(l["timed"] == "own" && l["lines"] == json!([[10.0, "First line here"], [14.5, "Second line"]]), "{l}");
    let two = |a: f64| json!({"timing": {"lines": [{"t0": a, "text": "First line here"}, {"t0": 14.5, "text": "Second line"}]}});
    let l = set(two(10.2));
    assert!(l["timed"] == "hand" && l["before"] == true && l["lines"][0] == json!([10.2, "First line here"]), "{l}");
    set(two(10.3));
    assert!(std::fs::read_to_string(&before).unwrap().contains("[00:10.00]First line here"), "the timing before was not kept");
    let l = set(json!({"forget_timing": true}));
    assert!(l["timed"] == "own" && l["lines"][0] == json!([10.0, "First line here"]) && l["before"] == false, "{l}");
    assert_eq!(e.listed(title)["lyrics"], "timed");
    assert!(set(json!({"text": ""}))["timed"].is_null() && lyrics("Api Song.lrc.old").is_file(), "the owner's own LRC is kept aside");

    // an LRC from another program in Windows' "ANSI": read, its é kept; the first save by hand over it keeps its own bytes beside
    let ansi = b"[00:10.00]Caf\xe9 line here\n[00:14.50]Second line\n";
    std::fs::write(&lrc, ansi).unwrap();
    let l = set(json!({}));
    assert!(l["timed"] == "own" && l["lines"][0] == json!([10.0, "Caf\u{e9} line here"]), "{l}");
    set(two(10.2));
    assert_eq!(std::fs::read(&before).unwrap(), ansi, "not kept as it was, byte for byte");
    assert_eq!(set(json!({"forget_timing": true}))["lines"][0], json!([10.0, "Caf\u{e9} line here"]));

    // Words given again. The same lines keep the timing; corrected ones carry a timing by hand over: an unchanged line keeps its
    // time, one corrected a little keeps its start, a new one waits to be set by hand.
    let starts =
        |l: &Value| l["timed_lines"].as_array().unwrap().iter().map(|l| (l["t0"].as_f64(), l["text"].as_str().unwrap().to_owned())).collect::<Vec<_>>();
    let line = |t: Option<f64>, text: &str| (t, text.to_owned());
    assert!(set(json!({"text": "First line here\nSecond line"}))["timed"].is_null(), "new words over an LRC given: it goes aside");
    set(two(10.0));
    let l = set(json!({"text": "First line here\n\nSecond line\n"}));
    assert_eq!((&l["timed"], starts(&l)), (&json!("hand"), vec![line(Some(10.0), "First line here"), line(Some(14.5), "Second line")]));
    let l = set(json!({"text": "First line here\nSecond lines\nA new line"}));
    let carried = vec![line(Some(10.0), "First line here"), line(Some(14.5), "Second lines"), line(None, "A new line")];
    assert_eq!((&l["timed"], starts(&l)), (&json!("hand"), carried.clone()));
    // A timing that lacks a written line (before 0.1.0.67 a line such as "Break the silence" was taken for a section label): the
    // editor gets it, untimed; the file is not touched until the editor saves.
    let without: String = std::fs::read_to_string(&lrc).unwrap().lines().filter(|l| !l.contains("A new line")).map(|l| format!("{l}\n")).collect();
    std::fs::write(&lrc, &without).unwrap();
    assert_eq!(starts(&set(json!({}))), carried);
    assert_eq!(std::fs::read_to_string(&lrc).unwrap(), without, "shown, not written");
    let s = e.ok("speech", json!({}));
    assert!(s["ready"].is_boolean() && s["to_fetch"].is_u64(), "{s}");
}

/// A text that Windows' own voice reads into a 16 kHz file, and when it says each word (seconds); None where it has no voice. (The
/// times it gives are of that rate, whatever the file's is.)
fn spoken(folder: &Path, wav: &Path, text: &str) -> Option<Vec<(f64, String)>> {
    const SAY: &str = r#"
$ErrorActionPreference = 'Stop'
Add-Type -ReferencedAssemblies System.Speech -TypeDefinition @'
using System; using System.Globalization; using System.Speech.AudioFormat; using System.Speech.Synthesis;
public static class Voice { public static void Say(string file, string text) { using (var v = new SpeechSynthesizer()) {
  v.SetOutputToWaveFile(file, new SpeechAudioFormatInfo(16000, AudioBitsPerSample.Sixteen, AudioChannel.Mono));
  v.SpeakProgress += (o, a) => Console.WriteLine(a.AudioPosition.TotalSeconds.ToString(CultureInfo.InvariantCulture) + " " + a.Text);
  v.Speak(text); } } }
'@
[Voice]::Say($args[0], $args[1])
"#;
    let script = folder.join("say.ps1");
    std::fs::write(&script, SAY).unwrap();
    let r = Command::new("powershell.exe").args(["-NoProfile", "-ExecutionPolicy", "Bypass", "-File"]).args([&script, wav]).arg(text).output().ok()?;
    let said =
        String::from_utf8_lossy(&r.stdout).lines().filter_map(|l| l.split_once(' ')).map(|(at, word)| Some((at.parse().ok()?, word.to_owned()))).collect();
    if r.status.success() { said } else { None }
}

/// The engine, the program that listens, CTranslate2's library and the model, all together: what Windows' own voice reads comes back
/// with every word where it was said. Tried only where all of that is (the model is a download: Settings, Lyrics).
#[test]
#[ignore = "needs the speech model, speech\\'s own build and a voice of Windows'"]
fn spoken_words_get_their_times() {
    let e = Engine::new("spoken");
    if e.ok("speech", json!({}))["ready"] != true {
        eprintln!("no speech model or no waveform-speech.exe here: not tried");
        return;
    }
    let lines = ["The morning light is coming over the hill", "We walk along the river until the evening", "Nothing in the world can stop us now"];
    let Some(said) = spoken(&e.dir, &e.root.join("songs").join("Spoken.wav"), &lines.join(". ")) else {
        eprintln!("Windows has no voice here: not tried");
        return;
    };
    let (code, out) = e.call("lyrics", json!({"song": "Spoken", "text": lines.join("\n"), "time": true}));
    assert_eq!(code, 0, "{out:?}");
    let (told, answer) = (&out[..out.len() - 1], &out[out.len() - 1]);
    assert!(!told.is_empty() && told.iter().all(|t| t["event"] == "progress"), "{told:?}");
    assert!(answer["heard"].as_f64().unwrap() > 0.9 && answer["timed"] == "auto", "{answer}");
    let timed = answer["timed_lines"].as_array().unwrap();
    assert_eq!(timed.iter().map(|l| l["text"].as_str().unwrap()).collect::<Vec<_>>(), lines);
    let times: Vec<f64> = timed.iter().flat_map(|l| l["words"].as_array().unwrap()).map(|t| t.as_f64().unwrap()).collect();
    assert_eq!(times.len(), said.len(), "{answer}");
    for ((at, word), heard) in said.iter().zip(&times) {
        // (most are within 0.1 s; Whisper lets a word after a pause begin in the pause)
        assert!((at - heard).abs() < 0.5, "\"{word}\" is said at {at:.2} s and timed at {heard:.2}: {said:?} {times:?}");
    }
}

/// A stretch of a song to listen to; the whole song for the timing editor, up to 30 minutes, at 48 kHz; past 15 minutes at 24 kHz:
/// no more memory in the app than 15 minutes take.
#[test]
#[ignore = "needs ffmpeg"]
fn a_song_to_listen_to() {
    let e = Engine::new("audio");
    let cut = |song: &str, start: f64, seconds: f64| -> (u32, usize) {
        let path = e.ok("audio", json!({"song": song, "start": start, "seconds": seconds, "out": e.path("clip/a.wav")}))["path"].clone();
        let bytes = std::fs::read(path.as_str().unwrap()).unwrap();
        (u32::from_le_bytes(bytes[24..28].try_into().unwrap()), bytes.len() / 4)
    };
    let (rate, frames) = cut("Api Song", 20.0, 3.0);
    assert!(rate == 48000 && frames.abs_diff(3 * 48000) < 100, "{rate} {frames}");
    let (rate, frames) = cut("Api Song", 0.0, 1800.0);
    assert!(rate == 48000 && frames.abs_diff(56 * 48000) < 100, "{rate} {frames}");
    let long = e.root.join("songs").join("Long Quiet.flac");
    let made = Command::new("ffmpeg").args(["-v", "error", "-f", "lavfi", "-i", "anullsrc=r=48000:cl=stereo", "-t", "960", "-c:a", "flac"]).arg(&long).status();
    assert!(made.unwrap().success());
    let (rate, frames) = cut("Long Quiet", 0.0, 1800.0);
    assert!(rate == 24000 && frames.abs_diff(960 * 24000) < 100, "{rate} {frames}");
    let left = std::fs::read_dir(e.dir.join("clip")).unwrap().count();
    assert_eq!(left, 1, "a half clip stayed");
}

/// A song written down for another program: every frame of it, its drops where its videos have them, through the app's command and the plain one.
#[test]
#[ignore = "needs ffmpeg"]
fn a_song_is_written_down_for_another_program() {
    let e = Engine::new("score");
    let out = e.path("scores/api.json");
    let said = e.ok("score", json!({"song": "Api Song", "fps": 30, "out": out}));
    let told: Value = serde_json::from_slice(&std::fs::read(&out).unwrap()).unwrap();
    assert_eq!((said["frames"].clone(), said["title"].clone()), (told["frames"].clone(), told["title"].clone()));
    let n = told["frames"].as_u64().unwrap() as usize;
    assert!(told["curves"].as_object().unwrap().values().all(|c| c.as_array().unwrap().len() == n));
    assert!((told["drops"][0]["start"].as_f64().unwrap() - 20.0).abs() < 0.05, "{}", told["drops"]);
    // The same by hand, from the song's file.
    let plain = e.path("plain.json");
    let ran = Command::new(EXE).args(["score", &e.song(), "--fps", "30", "--out", &plain]).current_dir(&e.root).output().unwrap();
    assert!(ran.status.success(), "{}", String::from_utf8_lossy(&ran.stderr));
    assert_eq!(serde_json::from_slice::<Value>(&std::fs::read(&plain).unwrap()).unwrap(), told);
    let wrong = Command::new(EXE).args(["score", &e.song(), "--fps", "29"]).current_dir(&e.root).output().unwrap();
    assert!(!wrong.status.success() && String::from_utf8_lossy(&wrong.stderr).contains("24, 25, 30, 50 or 60"));
}

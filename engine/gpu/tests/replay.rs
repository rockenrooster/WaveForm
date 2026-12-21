//! The GPU stage against Python's own frames: each look's frame, made from the GL calls Python made for it
//! (tools\parity\dump.py gpu writes them into .cache\parity, which git ignores), must be identical, and the programs'
//! text as this crate puts it together must be the text Python compiled. It needs a graphics card:
//! `cargo test --release -- --include-ignored` on the owner's machine, not in CI.

use std::path::Path;

#[test]
#[ignore = "needs a graphics card and the output of tools\\parity\\dump.py gpu"]
fn replays_pythons_frames_to_the_bit() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join("..");
    let base = root.join(".cache").join("parity").join("synthetic").join("python").join("gpu");
    let Ok(entries) = std::fs::read_dir(&base) else {
        eprintln!("no dumps at {}: run tools\\parity\\dump.py gpu first", base.display());
        return;
    };
    let ctx = waveform_gpu::Context::new().expect("an OpenGL 3.3 core context");
    let mut looks = 0;
    for dir in entries.filter_map(Result::ok).map(|e| e.path()).filter(|p| p.join("index.json").is_file()) {
        let out = waveform_gpu::replay::replay(&ctx, &dir, &root).unwrap_or_else(|e| panic!("{}: {e}", dir.display()));
        assert!(out.source_mismatch.is_empty(), "{}: programs put together differently: {:?}", out.look, out.source_mismatch);
        let (db, worst, share) = waveform_gpu::replay::psnr(&out.rust, &out.python);
        assert!(out.rust == out.python, "{}: not Python's frame: {db:.2} dB, worst {worst}, {share} of channels", out.look);
        looks += 1;
    }
    assert!(looks > 0, "no looks dumped in {}", base.display());
}

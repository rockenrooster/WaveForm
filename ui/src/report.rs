//! When something goes wrong on someone else's machine: a text report they can send, and the marker that tells the next
//! start WaveForm closed unexpectedly. The report holds this WaveForm, the PC (Windows, CPU, memory, graphics cards and
//! their drivers), what Windows itself recorded (WaveForm's crashes, with the module they happened in, and the graphics
//! driver resetting), what WaveForm was doing when it last closed unexpectedly, and the end of engine.log. It is written
//! to the Desktop as plain text; nothing is sent anywhere.

use std::os::windows::process::CommandExt;
use std::path::PathBuf;
use std::process::Command;

const CREATE_NO_WINDOW: u32 = 0x0800_0000;

/// Where a report being written leaves its answer: the file, or why there is none.
pub type Slot = std::sync::Arc<std::sync::Mutex<Option<Result<PathBuf, String>>>>;

/// Asks Windows about the PC and its logs. The first line is the Desktop folder.
const SCRIPT: &str = r#"
$ErrorActionPreference = 'SilentlyContinue'
[Console]::OutputEncoding = [Text.Encoding]::UTF8
"DESKTOP=" + [Environment]::GetFolderPath('Desktop')
"Made: " + (Get-Date -Format 'yyyy-MM-dd HH:mm')
$os = Get-CimInstance Win32_OperatingSystem
"Windows: $($os.Caption) $($os.Version), $([math]::Round($os.TotalVisibleMemorySize / 1MB, 1)) GB memory"
Get-CimInstance Win32_Processor | ForEach-Object { "CPU: $($_.Name.Trim())" }
Get-CimInstance Win32_VideoController | ForEach-Object { "Graphics: $($_.Name), driver $($_.DriverVersion)" }
""
"== Crashes of WaveForm that Windows recorded (14 days) =="
Get-WinEvent -FilterHashtable @{LogName = 'Application'; ProviderName = 'Application Error', 'Application Hang'; StartTime = (Get-Date).AddDays(-14)} |
    Where-Object { $_.Message -match 'WaveForm' } | Select-Object -First 10 |
    ForEach-Object { "--- $($_.TimeCreated)`n$($_.Message)" }
""
"== Graphics driver stopped responding and was reset (14 days) =="
Get-WinEvent -FilterHashtable @{LogName = 'System'; Id = 4101; StartTime = (Get-Date).AddDays(-14)} | Select-Object -First 10 |
    ForEach-Object { "--- $($_.TimeCreated)  $($_.Message)" }
"#;

fn marker() -> PathBuf {
    crate::cache::data_dir().join("running.txt")
}

/// At start: what the last run was doing if it did not close properly (a crash, or Windows stopped), then a new marker.
/// Not for screenshot runs, which run beside an open WaveForm.
pub fn started() -> Option<String> {
    if std::env::var_os("WAVEFORM_SCREENSHOT").is_some() {
        return None;
    }
    let last = std::fs::read_to_string(marker()).ok().filter(|t| !t.trim().is_empty());
    note("open");
    last
}

/// What WaveForm is doing now, kept for the next start in case it ends here (a render: the song and how far).
pub fn note(doing: &str) {
    if std::env::var_os("WAVEFORM_SCREENSHOT").is_some() {
        return;
    }
    let _ = std::fs::create_dir_all(crate::cache::data_dir());
    let _ = std::fs::write(marker(), format!("WaveForm {}: {doing}", crate::VERSION));
}

/// A clean close: no marker.
pub fn closed() {
    if std::env::var_os("WAVEFORM_SCREENSHOT").is_none() {
        let _ = std::fs::remove_file(marker());
    }
}

/// Writes the report and returns where. Takes a few seconds (PowerShell asks Windows): call it off the UI thread.
pub fn write(last_run: Option<&str>, settings: &str) -> Result<PathBuf, String> {
    let out = Command::new("powershell")
        .args(["-NoProfile", "-NonInteractive", "-ExecutionPolicy", "Bypass", "-Command", SCRIPT])
        .creation_flags(CREATE_NO_WINDOW)
        .output()
        .map(|o| String::from_utf8_lossy(&o.stdout).into_owned())
        .unwrap_or_else(|e| format!("(Windows could not be asked: {e})"));
    let (desktop, pc) = match out.split_once('\n') {
        Some((first, rest)) if first.starts_with("DESKTOP=") => (first.trim_start_matches("DESKTOP=").trim().to_string(), rest.to_string()),
        _ => (String::new(), out),
    };
    let log = std::fs::read_to_string(crate::cache::data_dir().join("engine.log")).unwrap_or_default();
    let lines: Vec<&str> = log.lines().collect();
    let tail = lines[lines.len().saturating_sub(400)..].join("\n");
    let text = format!(
        "WaveForm {version} report\n\n{pc}\n\n== When WaveForm last closed unexpectedly, it was ==\n{last}\n\n== Settings ==\n{settings}\n\n== The end of engine.log ==\n{tail}\n",
        version = crate::VERSION,
        pc = pc.trim_end(),
        last = last_run.unwrap_or("(it did not)"),
    );
    let folder = Some(PathBuf::from(desktop)).filter(|p| p.is_dir()).unwrap_or_else(crate::cache::data_dir);
    let path = folder.join("WaveForm report.txt");
    std::fs::write(&path, text.replace('\n', "\r\n")).map_err(|e| format!("The report could not be written to {}: {e}", path.display()))?;
    Ok(path)
}

/// An engine's exit code in words (a Windows crash code says what kind of crash).
pub fn exit_words(code: Option<i32>) -> String {
    let Some(code) = code else { return "it was ended".into() };
    let words = match code as u32 {
        1 | 2 => "an error",
        0xC000_0005 => "a crash in the engine or the graphics driver: access violation",
        0xC000_0409 => "a crash: stack buffer overrun",
        0xC000_0374 => "a crash: heap corruption",
        0xC000_00FD => "a crash: stack overflow",
        0xC000_0017 | 0xC000_012D => "out of memory",
        0xE06D_7363 => "a crash in a native library",
        0xC000_0142 => "a library failed to load",
        0xC000_013A => "it was ended",
        _ => "an unexpected end",
    };
    format!("{words}, code {:#010X}", code as u32)
}

#[cfg(test)]
mod tests {
    #[test]
    fn exit_codes_are_named() {
        assert!(super::exit_words(Some(0xC000_0005_u32 as i32)).contains("access violation"));
        assert!(super::exit_words(Some(0xC000_0005_u32 as i32)).ends_with("0xC0000005"));
        assert_eq!(super::exit_words(None), "it was ended");
    }

    #[test]
    #[ignore] // asks Windows through PowerShell and writes to the Desktop: cargo test -- --ignored report
    fn the_report_names_the_pc_and_its_graphics() {
        let path = super::write(Some("rendering a test"), "{}").unwrap();
        let text = std::fs::read_to_string(&path).unwrap();
        let _ = std::fs::remove_file(&path);
        assert!(text.contains("CPU: ") && text.contains("Graphics: ") && text.contains("rendering a test"), "{text}");
    }
}

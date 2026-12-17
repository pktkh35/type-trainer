//! อัปเดตอัตโนมัติจาก GitHub Releases
//!
//! ตอนเปิดโปรแกรมจะแสดงหน้าโหลดและเช็กเวอร์ชันล่าสุดใน thread แยก
//! ถ้ามีเวอร์ชันใหม่กว่า จะดาวน์โหลด `TypeTrainer.exe` มาแทนไฟล์เดิม แล้วเปิดโปรแกรมใหม่เอง
//! ถ้าเช็กหรืออัปเดตไม่ได้ (เช่น ไม่มีเน็ต) จะเข้าโปรแกรมตามปกติ

use std::io::{Read, Write};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use eframe::egui;

pub const REPO: &str = "pktkh35/type-trainer";
pub const ASSET_NAME: &str = "TypeTrainer.exe";
pub const CURRENT: &str = env!("CARGO_PKG_VERSION");

#[derive(Clone, Debug, PartialEq)]
pub enum UpdateState {
    Checking,
    UpToDate,
    Downloading { version: String, progress: f32 },
    /// ติดตั้งไฟล์ใหม่แล้ว รอเปิดโปรแกรมใหม่
    Installed { version: String },
    /// ใช้เมื่อไม่ได้รันบน Windows หรือไม่มีไฟล์ exe ใน release
    Available { version: String },
    Failed(String),
}

pub type Shared = Arc<Mutex<UpdateState>>;

/// ใส่ให้โปรแกรมที่เปิดใหม่หลังอัปเดต จะได้ไม่เช็กซ้ำ (กันวนอัปเดต-เปิดใหม่ไม่จบ)
const UPDATED_FLAG: &str = "--updated";

pub fn spawn_check(ctx: egui::Context) -> Shared {
    if std::env::args().any(|a| a == UPDATED_FLAG) {
        return Arc::new(Mutex::new(UpdateState::UpToDate));
    }
    let state: Shared = Arc::new(Mutex::new(UpdateState::Checking));
    let st = state.clone();
    let spawned = std::thread::Builder::new()
        .name("updater".into())
        .spawn(move || {
            let result = run(&st, &ctx);
            if let Err(e) = result {
                set(&st, &ctx, UpdateState::Failed(e));
            }
        });
    if let Err(e) = spawned {
        // ห้ามค้างที่ Checking ไม่งั้นติดหน้าโหลดตลอด
        if let Ok(mut g) = state.lock() {
            *g = UpdateState::Failed(e.to_string());
        }
    }
    state
}

fn set(st: &Shared, ctx: &egui::Context, s: UpdateState) {
    if let Ok(mut g) = st.lock() {
        *g = s;
    }
    ctx.request_repaint();
}

fn agent() -> ureq::Agent {
    ureq::Agent::config_builder()
        .timeout_global(Some(Duration::from_secs(120)))
        .build()
        .new_agent()
}

fn run(st: &Shared, ctx: &egui::Context) -> Result<(), String> {
    let agent = agent();
    let url = format!("https://api.github.com/repos/{REPO}/releases/latest");
    let json: serde_json::Value = agent
        .get(&url)
        .header("User-Agent", "type-trainer-updater")
        .header("Accept", "application/vnd.github+json")
        // ผู้ใช้รออยู่หน้าโหลด เน็ตมีปัญหาต้องยอมแพ้เร็ว
        .config()
        .timeout_global(Some(Duration::from_secs(8)))
        .build()
        .call()
        .map_err(|e| format!("เช็กอัปเดตไม่ได้: {e}"))?
        .body_mut()
        .read_json()
        .map_err(|e| format!("อ่านข้อมูลอัปเดตไม่ได้: {e}"))?;

    let tag = json["tag_name"].as_str().unwrap_or_default();
    let latest = tag.trim_start_matches('v').to_string();
    if !is_newer(&latest, CURRENT) {
        set(st, ctx, UpdateState::UpToDate);
        return Ok(());
    }

    let asset_url = json["assets"]
        .as_array()
        .and_then(|a| a.iter().find(|x| x["name"].as_str() == Some(ASSET_NAME)))
        .and_then(|x| x["browser_download_url"].as_str())
        .map(str::to_string);

    let Some(asset_url) = asset_url.filter(|_| cfg!(windows)) else {
        set(st, ctx, UpdateState::Available { version: latest });
        return Ok(());
    };

    set(st, ctx, UpdateState::Downloading { version: latest.clone(), progress: 0.0 });
    let tmp = std::env::temp_dir().join(format!("TypeTrainer-{latest}.exe"));
    download(&agent, &asset_url, &tmp, |p| {
        set(st, ctx, UpdateState::Downloading { version: latest.clone(), progress: p });
    })?;

    // แทนที่ไฟล์ exe ที่กำลังรันอยู่ (Windows อนุญาตผ่าน self_replace)
    let replaced = self_replace::self_replace(&tmp);
    let _ = std::fs::remove_file(&tmp);
    replaced.map_err(|e| format!("ติดตั้งอัปเดตไม่ได้ (ลองย้ายโปรแกรมไปโฟลเดอร์ที่เขียนไฟล์ได้): {e}"))?;

    set(st, ctx, UpdateState::Installed { version: latest });
    Ok(())
}

fn download(agent: &ureq::Agent, url: &str, dest: &std::path::Path, mut on_progress: impl FnMut(f32)) -> Result<(), String> {
    let resp = agent
        .get(url)
        .header("User-Agent", "type-trainer-updater")
        .call()
        .map_err(|e| format!("ดาวน์โหลดอัปเดตไม่ได้: {e}"))?;
    let total = resp.body().content_length().unwrap_or(0);
    let mut reader = resp.into_body().into_reader();
    let mut file = std::fs::File::create(dest).map_err(|e| e.to_string())?;
    let mut buf = vec![0u8; 64 * 1024];
    let mut done: u64 = 0;
    let mut last_report = 0.0f32;
    loop {
        let n = reader.read(&mut buf).map_err(|e| format!("ดาวน์โหลดสะดุด: {e}"))?;
        if n == 0 {
            break;
        }
        file.write_all(&buf[..n]).map_err(|e| e.to_string())?;
        done += n as u64;
        if total > 0 {
            let p = done as f32 / total as f32;
            if p - last_report >= 0.05 {
                last_report = p;
                on_progress(p);
            }
        }
    }
    file.flush().map_err(|e| e.to_string())?;
    if total > 0 && done != total {
        return Err("ไฟล์อัปเดตไม่ครบ".into());
    }
    if done < 100 * 1024 {
        return Err("ไฟล์อัปเดตเล็กผิดปกติ".into());
    }
    Ok(())
}

/// เปรียบเทียบเวอร์ชันแบบ x.y.z
pub fn is_newer(latest: &str, current: &str) -> bool {
    fn parse(v: &str) -> Option<(u32, u32, u32)> {
        let mut it = v.split('.').map(|p| p.trim().parse::<u32>().ok());
        Some((it.next()??, it.next().flatten().unwrap_or(0), it.next().flatten().unwrap_or(0)))
    }
    match (parse(latest), parse(current)) {
        (Some(a), Some(b)) => a > b,
        _ => false,
    }
}

/// เปิดโปรแกรมตัวใหม่แล้วปิดตัวเดิม
pub fn relaunch(ctx: &egui::Context) -> bool {
    let ok = std::env::current_exe()
        .is_ok_and(|exe| std::process::Command::new(exe).arg(UPDATED_FLAG).spawn().is_ok());
    if ok {
        ctx.send_viewport_cmd(egui::ViewportCommand::Close);
    }
    ok
}

#[cfg(test)]
mod tests {
    use super::is_newer;
    #[test]
    fn versions() {
        assert!(is_newer("0.2.0", "0.1.0"));
        assert!(is_newer("1.0", "0.9.9"));
        assert!(!is_newer("0.2.0", "0.2.0"));
        assert!(!is_newer("0.1.9", "0.2.0"));
        assert!(!is_newer("", "0.2.0"));
    }
}

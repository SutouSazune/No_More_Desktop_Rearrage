use std::io;
use std::path::Path;
use std::process::Command;
use std::time::Duration;

use winreg::enums::*;
use winreg::reg_value::RegValue;
use winreg::RegKey;

use crate::i18n::{self, Lang};
use crate::profile::{self, Profile, ProfileValue};

/// Windows lưu layout icon desktop (giá trị FFL, FFlags, IconSize...) tại key này.
const DESKTOP_KEY: &str = r"Software\Microsoft\Windows\Shell\Bags\1\Desktop";
const RUN_KEY: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";
const RUN_VALUE: &str = "NoMoreDesktopRearrange";

fn open_desktop_key(write: bool) -> io::Result<RegKey> {
    let hkcu = RegKey::predef(HKEY_CURRENT_USER);
    let flags = if write { KEY_READ | KEY_WRITE } else { KEY_READ };
    match hkcu.open_subkey_with_flags(DESKTOP_KEY, flags) {
        Ok(k) => Ok(k),
        Err(e) => {
            if write && e.kind() == io::ErrorKind::NotFound {
                hkcu.create_subkey(DESKTOP_KEY).map(|(k, _)| k)
            } else {
                Err(e)
            }
        }
    }
}

/// Chụp layout icon hiện tại từ registry (chỉ đọc, không đổi gì).
pub fn capture_profile(lang: Lang) -> Result<Profile, String> {
    let key = open_desktop_key(false).map_err(|e| e.to_string())?;
    let mut values = Vec::new();
    for item in key.enum_values() {
        let (name, val) = item.map_err(|e| e.to_string())?;
        values.push(ProfileValue {
            name,
            vtype: val.vtype as u32,
            data: profile::encode(&val.bytes),
        });
    }
    if values.is_empty() {
        return Err(i18n::strings(lang).cap_no_layout.to_string());
    }
    Ok(Profile::new(values))
}

/// Ghi layout đã lưu vào registry.
fn write_profile(profile: &Profile) -> Result<(), String> {
    let key = open_desktop_key(true).map_err(|e| e.to_string())?;
    // Xoá giá trị cũ để tránh dữ liệu thừa từ layout khác.
    let old: Vec<String> = key
        .enum_values()
        .filter_map(|r| r.ok())
        .map(|(n, _)| n)
        .collect();
    for name in old {
        let _ = key.delete_value(name);
    }
    for v in &profile.values {
        let data = profile::decode(&v.data)?;
        let reg_value = RegValue {
            bytes: data,
            vtype: reg_type_from_u32(v.vtype),
        };
        key.set_raw_value(&v.name, &reg_value).map_err(|e| e.to_string())?;
    }
    Ok(())
}

/// winreg 0.55 không có From<u32> cho RegType, nên map thủ công.
fn reg_type_from_u32(t: u32) -> RegType {
    match t {
        0 => REG_NONE,
        1 => REG_SZ,
        2 => REG_EXPAND_SZ,
        3 => REG_BINARY,
        4 => REG_DWORD,
        5 => REG_DWORD_BIG_ENDIAN,
        6 => REG_LINK,
        7 => REG_MULTI_SZ,
        8 => REG_RESOURCE_LIST,
        9 => REG_FULL_RESOURCE_DESCRIPTOR,
        10 => REG_RESOURCE_REQUIREMENTS_LIST,
        11 => REG_QWORD,
        _ => REG_BINARY,
    }
}

fn kill_explorer() {
    use std::process::Stdio;
    // Không dùng .output(): khi parent là GUI app (windows_subsystem="windows"),
    // pipe stdout/stderr không bao giờ đóng -> treo vô hạn. Chỉ chờ exit code.
    let _ = Command::new("taskkill")
        .args(["/f", "/im", "explorer.exe"])
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status();
}

fn start_explorer() {
    let windir = std::env::var("WINDIR").unwrap_or_else(|_| "C:\\Windows".into());
    let _ = Command::new(format!("{windir}\\explorer.exe")).spawn();
}

/// Khôi phục layout: kill explorer -> ghi registry -> khởi động lại explorer.
pub fn apply_profile(lang: Lang) -> Result<(), String> {
    let path = profile::profile_path();
    if !Path::new(&path).exists() {
        return Err(i18n::strings(lang).apply_no_file.to_string());
    }
    let profile = Profile::load(&path)?;
    kill_explorer();
    std::thread::sleep(Duration::from_millis(500));
    let result = write_profile(&profile);
    start_explorer();
    result
}

// ===== Auto-start sau mỗi lần đăng nhập =====

fn run_key(write: bool) -> io::Result<RegKey> {
    let hkcu = RegKey::predef(HKEY_CURRENT_USER);
    let flags = if write { KEY_READ | KEY_WRITE } else { KEY_READ };
    hkcu.open_subkey_with_flags(RUN_KEY, flags)
}

pub fn is_autostart_enabled() -> bool {
    run_key(false)
        .and_then(|k| k.get_raw_value(RUN_VALUE))
        .is_ok()
}

pub fn set_autostart(on: bool) -> Result<(), String> {
    let key = run_key(true).map_err(|e| e.to_string())?;
    if on {
        let exe = std::env::current_exe().map_err(|e| e.to_string())?;
        let cmd = format!("\"{}\" --apply", exe.display());
        key.set_value(RUN_VALUE, &cmd).map_err(|e| e.to_string())?;
    } else {
        let _ = key.delete_value(RUN_VALUE);
    }
    Ok(())
}

/// Ghi lỗi ra file log cạnh profile (hữu ích ở chế độ --apply không có cửa sổ).
pub fn write_error_log(msg: &str) {
    let path = profile::profile_path().with_file_name("error.log");
    let _ = std::fs::write(path, format!("[{}]\n{}\n", chrono::Local::now(), msg));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_desktop_layout() {
        // Chỉ đọc registry hiện tại, tuyệt đối an toàn.
        match capture_profile(crate::i18n::Lang::En) {
            Ok(p) => assert!(!p.values.is_empty()),
            Err(e) => eprintln!("skip (máy chưa có layout desktop): {e}"),
        }
    }

    #[test]
    fn profile_roundtrip() {
        let p = Profile::new(vec![ProfileValue {
            name: "FFL".into(),
            vtype: 3,
            data: profile::encode(&[1, 2, 3, 4]),
        }]);
        let path = std::env::temp_dir().join("nmdr_test_profile.json");
        p.save(&path).unwrap();
        let loaded = Profile::load(&path).unwrap();
        assert_eq!(loaded.values.len(), 1);
        assert_eq!(profile::decode(&loaded.values[0].data).unwrap(), vec![1, 2, 3, 4]);
        let _ = std::fs::remove_file(path);
    }
}

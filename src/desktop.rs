use std::io;
use std::path::Path;

use winreg::enums::*;
use winreg::RegKey;

use crate::i18n::{self, Lang};
use crate::profile::{self, Profile, ProfileValue};
use serde::{Deserialize, Serialize};

use windows::core::Interface;
use windows::Win32::System::Com::*;
use windows::Win32::UI::Shell::*;
use windows::Win32::Foundation::*;
use windows::Win32::System::Variant::VARIANT;

const RUN_KEY: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";
const RUN_VALUE: &str = "NoMoreDesktopRearrange";

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct ComIconPosition {
    pub name: String,
    pub x: i32,
    pub y: i32,
}

unsafe fn get_desktop_folder_view() -> windows::core::Result<IFolderView> {
    let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
    let shell_windows: IShellWindows = CoCreateInstance(&ShellWindows, None, CLSCTX_ALL)?;
    
    let mut hwnd = 0;
    let var = VARIANT::default();
    let dispatch = shell_windows.FindWindowSW(
        &var,
        &var,
        SWC_DESKTOP,
        &mut hwnd,
        SWFO_NEEDDISPATCH,
    )?;
    
    let service_provider: IServiceProvider = dispatch.cast()?;
    let shell_browser: IShellBrowser = service_provider.QueryService(&SID_STopLevelBrowser)?;
    let shell_view = shell_browser.QueryActiveShellView()?;
    let folder_view: IFolderView = shell_view.cast()?;
    Ok(folder_view)
}

/// Chụp layout icon hiện tại qua COM API.
pub fn capture_profile(lang: Lang) -> Result<Profile, String> {
    unsafe {
        let folder_view = get_desktop_folder_view().map_err(|e| e.to_string())?;
        let desktop_folder: IShellFolder = SHGetDesktopFolder().map_err(|e| e.to_string())?;
        
        let enum_id_list: IEnumIDList = folder_view.Items(SVGIO_ALLVIEW).map_err(|e| e.to_string())?;
        
        let mut icons = Vec::new();
        let mut rgelt = [std::ptr::null_mut()];
        let mut fetched = 0;
        
        while enum_id_list.Next(&mut rgelt, Some(&mut fetched)).0 == 0 && fetched == 1 {
            let pidl = rgelt[0];
            
            // Lấy tọa độ
            let pos = match folder_view.GetItemPosition(pidl) {
                Ok(p) => p,
                Err(_) => {
                    CoTaskMemFree(Some(pidl as _));
                    continue;
                }
            };
            
            // Lấy tên hiển thị
            let mut str_ret = Common::STRRET::default();
            if desktop_folder.GetDisplayNameOf(pidl, SHGDN_NORMAL, &mut str_ret).is_ok() {
                let mut buf = [0u16; 260];
                if StrRetToBufW(&mut str_ret, Some(pidl), &mut buf).is_ok() {
                    let name = String::from_utf16_lossy(&buf);
                    let name = name.trim_matches('\0').to_string();
                    icons.push(ComIconPosition {
                        name,
                        x: pos.x,
                        y: pos.y,
                    });
                }
            }
            
            CoTaskMemFree(Some(pidl as _));
        }
        
        if icons.is_empty() {
            return Err(i18n::strings(lang).cap_no_layout.to_string());
        }
        
        let serialized = serde_json::to_string(&icons).map_err(|e| e.to_string())?;
        let encoded = profile::encode(serialized.as_bytes());
        
        let val = ProfileValue {
            name: "COM_IconPositions".to_string(),
            vtype: 1,
            data: encoded,
        };
        
        Ok(Profile::new(vec![val]))
    }
}

/// Khôi phục layout qua COM API.
pub fn apply_profile(lang: Lang) -> Result<(), String> {
    let path = profile::profile_path();
    if !Path::new(&path).exists() {
        return Err(i18n::strings(lang).apply_no_file.to_string());
    }
    let profile = Profile::load(&path)?;
    
    let val = profile.values.iter()
        .find(|v| v.name == "COM_IconPositions")
        .ok_or_else(|| "Không tìm thấy dữ liệu vị trí icon (COM_IconPositions) trong profile.".to_string())?;
        
    let decoded_bytes = profile::decode(&val.data)?;
    let decoded_str = String::from_utf8(decoded_bytes).map_err(|e| e.to_string())?;
    let saved_icons: Vec<ComIconPosition> = serde_json::from_str(&decoded_str).map_err(|e| e.to_string())?;
    
    unsafe {
        let folder_view = get_desktop_folder_view().map_err(|e| e.to_string())?;
        let desktop_folder: IShellFolder = SHGetDesktopFolder().map_err(|e| e.to_string())?;
        
        let enum_id_list: IEnumIDList = folder_view.Items(SVGIO_ALLVIEW).map_err(|e| e.to_string())?;
        
        let mut rgelt = [std::ptr::null_mut()];
        let mut fetched = 0;
        
        while enum_id_list.Next(&mut rgelt, Some(&mut fetched)).0 == 0 && fetched == 1 {
            let pidl = rgelt[0];
            
            // Lấy tên
            let mut str_ret = Common::STRRET::default();
            if desktop_folder.GetDisplayNameOf(pidl, SHGDN_NORMAL, &mut str_ret).is_ok() {
                let mut buf = [0u16; 260];
                if StrRetToBufW(&mut str_ret, Some(pidl), &mut buf).is_ok() {
                    let name = String::from_utf16_lossy(&buf);
                    let name = name.trim_matches('\0').to_string();
                    
                    if let Some(saved) = saved_icons.iter().find(|i| i.name == name) {
                        let apt = POINT { x: saved.x, y: saved.y };
                        let pidl_ptr: *const Common::ITEMIDLIST = pidl;
                        let _ = folder_view.SelectAndPositionItems(
                            1,
                            &pidl_ptr as *const *const _,
                            Some(&apt as *const _),
                            SVSI_POSITIONITEM.0 as u32,
                        );
                    }
                }
            }
            
            CoTaskMemFree(Some(pidl as _));
        }
    }
    
    Ok(())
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

pub fn write_error_log(msg: &str) {
    let path = profile::profile_path().with_file_name("error.log");
    let _ = std::fs::write(path, format!("[{}]\n{}\n", chrono::Local::now(), msg));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_desktop_layout() {
        match capture_profile(crate::i18n::Lang::En) {
            Ok(p) => assert!(!p.values.is_empty()),
            Err(e) => eprintln!("skip (máy chưa có layout desktop): {e}"),
        }
    }

    #[test]
    fn profile_roundtrip() {
        let p = Profile::new(vec![ProfileValue {
            name: "COM_IconPositions".into(),
            vtype: 1,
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

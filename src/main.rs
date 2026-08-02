#![windows_subsystem = "windows"]

mod desktop;
mod i18n;
mod profile;
mod ui;

fn main() {
    let args: Vec<String> = std::env::args().collect();

    // Chế độ tự động: chạy khi đăng nhập, hiện splash khôi phục icon rồi tự thoát hoàn toàn.
    if args.iter().any(|a| a == "--apply") {
        if let Err(e) = ui::run_apply() {
            desktop::write_error_log(&format!("Apply UI error: {e}"));
        }
        return;
    }

    // Chế độ GUI: thiết lập và lưu profile.
    if let Err(e) = ui::run() {
        desktop::write_error_log(&format!("GUI error: {e}"));
    }
}

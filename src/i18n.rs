use std::path::PathBuf;

/// Ngôn ngữ giao diện: mặc định tiếng Anh, tiếng Việt là tuỳ chọn.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Lang {
    En,
    Vi,
}

impl Lang {
    pub fn code(self) -> &'static str {
        match self {
            Lang::En => "en",
            Lang::Vi => "vi",
        }
    }

    pub fn from_code(s: &str) -> Lang {
        if s.trim().eq_ignore_ascii_case("vi") {
            Lang::Vi
        } else {
            Lang::En
        }
    }
}

/// Toàn bộ chuỗi giao diện, gọn gàng, không caption dư thừa.
pub struct Strings {
    pub header_sub: &'static str,
    pub pill_working: &'static str,
    pub pill_active: &'static str,
    pub pill_setup: &'static str,
    pub pill_paused: &'static str,
    pub card_profile: &'static str,
    pub card_autostart: &'static str,
    pub card_status: &'static str,
    pub card_howto: &'static str,
    pub btn_save: &'static str,
    pub btn_apply: &'static str,
    pub autostart_title: &'static str,
    pub autostart_desc: &'static str,
    pub row_profile: &'static str,
    pub saved: &'static str,
    pub not_saved: &'static str,
    pub saved_at: &'static str,
    pub no_profile: &'static str,
    pub row_autostart: &'static str,
    pub on: &'static str,
    pub off: &'static str,
    pub step1: &'static str,
    pub step2: &'static str,
    pub step3: &'static str,
    pub step4: &'static str,
    pub save_ok: &'static str,
    pub apply_no_profile: &'static str,
    pub autostart_on: &'static str,
    pub autostart_off: &'static str,
    pub autostart_err: &'static str,
    pub err: &'static str,
    pub footer: &'static str,
    pub splash_working: &'static str,
    pub splash_done: &'static str,
    pub splash_err: &'static str,
    pub cap_no_layout: &'static str,
    pub apply_no_file: &'static str,
}

impl Strings {
    /// Thay {0} trong template bằng giá trị thật.
    pub fn fmt(&self, tpl: &'static str, arg: &str) -> String {
        tpl.replace("{0}", arg)
    }
}

const EN: Strings = Strings {
    header_sub: "Keeps desktop icons in place",
    pill_working: "Working…",
    pill_active: "Active",
    pill_setup: "Setup needed",
    pill_paused: "Paused",
    card_profile: "Profile",
    card_autostart: "Start with Windows",
    card_status: "Status",
    card_howto: "How to use",
    btn_save: "Save Profile",
    btn_apply: "Apply Now",
    autostart_title: "Restore icons at sign-in",
    autostart_desc: "Applies the saved layout, then exits.",
    row_profile: "Profile",
    saved: "Saved",
    not_saved: "Not saved",
    saved_at: "Saved at {0}",
    no_profile: "No profile",
    row_autostart: "Start with Windows",
    on: "ON",
    off: "OFF",
    step1: "Turn off auto-arrange icons",
    step2: "Place icons as you like",
    step3: "Click Save Profile",
    step4: "Enable Start with Windows",
    save_ok: "Profile saved",
    apply_no_profile: "Save a profile first",
    autostart_on: "Start with Windows: ON",
    autostart_off: "Start with Windows: OFF",
    autostart_err: "Autostart error: {0}",
    err: "Error: {0}",
    footer: "v{0}",
    splash_working: "Restoring icon layout…",
    splash_done: "Done. Closing…",
    splash_err: "Unknown error",
    cap_no_layout: "No icon layout found.\nTurn off 'Auto arrange icons' (right-click desktop → View), then try again.",
    apply_no_file: "No profile. Open the app and click 'Save Profile' first.",
};

const VI: Strings = Strings {
    header_sub: "Giữ icon desktop cố định",
    pill_working: "Đang xử lý…",
    pill_active: "Đang hoạt động",
    pill_setup: "Cần lưu profile",
    pill_paused: "Tạm dừng",
    card_profile: "Profile",
    card_autostart: "Khởi động cùng Windows",
    card_status: "Trạng thái",
    card_howto: "Cách dùng",
    btn_save: "Lưu Profile",
    btn_apply: "Áp dụng ngay",
    autostart_title: "Tự khôi phục khi đăng nhập",
    autostart_desc: "Áp layout đã lưu rồi tự thoát.",
    row_profile: "Profile",
    saved: "Đã lưu",
    not_saved: "Chưa lưu",
    saved_at: "Đã lưu lúc {0}",
    no_profile: "Chưa có profile",
    row_autostart: "Khởi động cùng Windows",
    on: "BẬT",
    off: "TẮT",
    step1: "Tắt 'Tự sắp xếp icon'",
    step2: "Sắp xếp icon theo ý thích",
    step3: "Bấm 'Lưu Profile'",
    step4: "Bật 'Khởi động cùng Windows'",
    save_ok: "Đã lưu profile",
    apply_no_profile: "Hãy lưu profile trước",
    autostart_on: "Đã bật khởi động cùng Windows",
    autostart_off: "Đã tắt khởi động cùng Windows",
    autostart_err: "Lỗi bật tự động: {0}",
    err: "Lỗi: {0}",
    footer: "v{0}",
    splash_working: "Đang khôi phục vị trí icon…",
    splash_done: "Xong. Đóng lại…",
    splash_err: "Lỗi không xác định",
    cap_no_layout: "Không tìm thấy dữ liệu vị trí icon.\nHãy TẮT 'Tự sắp xếp icon' (chuột phải desktop → View) rồi thử lại.",
    apply_no_file: "Chưa có profile. Mở app và bấm 'Lưu Profile' trước.",
};

pub fn strings(lang: Lang) -> &'static Strings {
    match lang {
        Lang::En => &EN,
        Lang::Vi => &VI,
    }
}

/// File lưu lựa chọn ngôn ngữ, đặt cạnh exe (cùng chỗ profile.json).
pub fn lang_path() -> PathBuf {
    std::env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(|d| d.to_path_buf()))
        .unwrap_or_else(|| PathBuf::from("."))
        .join("lang.txt")
}

pub fn read_lang() -> Lang {
    std::fs::read_to_string(lang_path())
        .ok()
        .map(|s| Lang::from_code(&s))
        .unwrap_or(Lang::En)
}

pub fn write_lang(lang: Lang) {
    let _ = std::fs::write(lang_path(), lang.code());
}

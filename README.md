# No More Desktop Rearrange

![Rust](https://img.shields.io/badge/Rust-black?style=for-the-badge&logo=rust&logoColor=white)
![Windows](https://img.shields.io/badge/Windows-0078D6?style=for-the-badge&logo=windows&logoColor=white)

Keep your desktop icons exactly where you left them after every reboot. Say goodbye to Windows automatically scrambling your carefully arranged desktop icons!

## ✨ Features

- **Automatic Icon Restoration**: Automatically restores your icons to their saved positions every time you sign in to Windows.
- **Zero Background Resource Usage**: The app only runs at startup to restore the layout and then completely exits. **No RAM or CPU consumed** in the background.
- **Modern & Lightweight UI**: Built with `eframe` / `egui`, the interface is clean, ultra-lightweight, and easy to use.
- **Multi-language Support**: Supports English and Vietnamese.
- **Highly Optimized**: The executable is optimized for minimal size and smooth performance.

## 🚀 How to Use

For the app to work correctly, please follow these steps:

1. **Turn off 'Auto arrange icons'**
   - Right-click on an empty space on your Desktop.
   - Select **View** -> Uncheck **Auto arrange icons**.
2. **Arrange icons as you like**
   - Drag and drop your icons to arrange them exactly how you want.
3. **Save Profile**
   - Open the **No More Desktop Rearrange** app.
   - Click the **Save Profile** button to memorize the current layout.
4. **Enable Start with Windows**
   - Toggle the switch for **Start with Windows** so the app can automatically restore your layout on startup.

> **Note**: Whenever you move icons or add new ones and want to keep that layout, just open the app and click **Save Profile** again.

## 📥 Installation

1. Go to the [Releases](../../releases/latest) page.
2. Download the `no-more-desktop-rearrange.exe` file.
3. Place the file in a permanent folder (e.g., `C:\Tools\`).
4. Run the executable to set it up.

## 🛠 For Developers (Build from source)

This project is written entirely in **Rust**. To build it yourself, you need to install [Rust and Cargo](https://rustup.rs/).

```bash
# Clone the repository
git clone https://github.com/YOUR_USERNAME/No_More_Desktop_Rearrage.git
cd No_More_Desktop_Rearrage

# Build optimized release
cargo build --release
```

The executable will be located at: `target/release/no-more-desktop-rearrange.exe`.

## 📜 License
This project is licensed under the MIT License. You are free to modify and distribute it.

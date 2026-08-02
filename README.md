# No More Desktop Rearrange

![Rust](https://img.shields.io/badge/Rust-black?style=for-the-badge&logo=rust&logoColor=white)
![Windows](https://img.shields.io/badge/Windows-0078D6?style=for-the-badge&logo=windows&logoColor=white)

Giữ icon desktop của bạn luôn đúng vị trí sau mỗi lần khởi động máy tính. Không còn nỗi lo Windows tự động xáo trộn các icon trên màn hình của bạn!

## ✨ Tính năng nổi bật

- **Khôi phục vị trí icon tự động**: Tự động đưa các icon về đúng vị trí đã lưu mỗi khi bạn đăng nhập vào Windows.
- **Không chạy ngầm**: Ứng dụng chỉ chạy lên lúc khởi động để khôi phục icon rồi tự động thoát hoàn toàn, **không tiêu tốn RAM hay CPU** của hệ thống.
- **Giao diện hiện đại & Đơn giản**: Được xây dựng bằng thư viện đồ hoạ tối ưu (`eframe` / `egui`), giao diện gọn gàng, siêu nhẹ và dễ sử dụng.
- **Hỗ trợ đa ngôn ngữ**: Hỗ trợ Tiếng Việt và Tiếng Anh.
- **Tối ưu cực nhẹ**: File thực thi (`.exe`) được tối ưu hoá kích thước nhỏ nhất, hoạt động trơn tru.

## 🚀 Hướng dẫn sử dụng

Để ứng dụng hoạt động chính xác, vui lòng làm theo các bước sau:

1. **Tắt 'Tự sắp xếp icon' (Auto arrange icons)**
   - Click chuột phải vào khoảng trống trên Desktop
   - Chọn **View** -> Bỏ tick ở mục **Auto arrange icons**
2. **Sắp xếp icon theo ý thích**
   - Kéo thả và sắp xếp các icon trên desktop theo ý muốn của bạn.
3. **Lưu Profile**
   - Mở ứng dụng **No More Desktop Rearrange**.
   - Bấm vào nút **Lưu Profile** (Save Profile) để ghi nhớ vị trí hiện tại.
4. **Bật Khởi động cùng Windows**
   - Gạt công tắc ở mục **Khởi động cùng Windows** (Start with Windows) để ứng dụng tự động khôi phục vị trí icon mỗi lần khởi động máy.

> **Lưu ý**: Bất cứ khi nào bạn thay đổi vị trí icon hoặc thêm icon mới và muốn giữ lại vị trí đó, hãy mở ứng dụng và bấm **Lưu Profile** lần nữa.

## 📥 Cài đặt

1. Truy cập trang [Releases](../../releases/latest).
2. Tải xuống file `no-more-desktop-rearrange.exe`.
3. Đặt file vào một thư mục cố định (ví dụ: `C:\Tools\`).
4. Chạy file exe để thiết lập.

## 🛠 Dành cho Lập trình viên (Build từ mã nguồn)

Dự án được viết hoàn toàn bằng **Rust**. Để tự build dự án, bạn cần cài đặt [Rust và Cargo](https://rustup.rs/).

```bash
# Clone kho lưu trữ
git clone https://github.com/YOUR_USERNAME/No_More_Desktop_Rearrage.git
cd No_More_Desktop_Rearrage

# Build tối ưu (Release)
cargo build --release
```

File thực thi sẽ nằm tại: `target/release/no-more-desktop-rearrange.exe`.

## 📜 Giấy phép
Dự án được phát hành dưới giấy phép MIT (MIT License). Bạn có thể tự do sửa đổi và phân phối.

//! Khung ảnh dùng chung cho mọi thẻ (Sửa chữa; sau này Danh sách thiết bị, vật tư). Cách dùng: `read.md` mục 9n.
//!
//! - `nen`: chọn ảnh, nén trên trình duyệt (1600 px, JPEG 0,8), gửi lên địa chỉ do thẻ truyền vào.
//! - `gio_chup`: đọc giờ chụp trong ảnh (trước khi nén).
//! - `HangGuiAnh`: gửi ảnh ngầm sau khi form đã lưu và đóng (context, tạo ở `app.rs`).
//! - `AnhForm` + `AnhChon`: ô chọn ảnh + xem trước + bỏ ảnh, giới hạn số ảnh; form gửi bằng `picks.lay().await` (chờ nén xong).
//! - `OThemAnh`, `ODangXuLy`: ô thêm ảnh, ô đang xử lý, dùng riêng ở chỗ chọn là gửi luôn.
//! - `AnhKhung`: ảnh trong khung, có dấu chờ và chữ thay thế khi lỗi.
//! - `DaiAnh`: dải ảnh nhỏ (đã lưu trên server), bấm/rê chuột để phóng to.
//! - `XemNhanh` + `KhungXemNhanh` + `AnhDong`: ảnh trong danh sách, cao bằng dòng; rê chuột vào dòng hiện ảnh lớn, bấm thì phóng to.
//! - `AnhNho` + `AnhPhongTo` + `PhongTo`: phần phóng to, dùng riêng khi cần ghép ảnh nhỏ vào chỗ khác.

mod chon;
mod dai;
pub mod gio_chup;
mod hang_gui;
mod khung;
pub mod nen;
mod phong_to;
mod xem_nhanh;

pub use chon::{AnhChon, AnhForm, ODangXuLy, OThemAnh};
pub use dai::DaiAnh;
pub use hang_gui::{gui_ben, HangGuiAnh};
pub use khung::AnhKhung;
pub use nen::{KhoTep, Picked, Tep};
#[cfg(feature = "hydrate")]
pub use nen::ve as ve_anh;
pub use phong_to::{AnhNho, AnhPhongTo, PhongTo};
pub use xem_nhanh::{AnhDong, KhungXemNhanh, XemNhanh, ANH_KIN_O, TD_ANH};

/// Cỡ chung của ảnh nhỏ và ô thêm ảnh.
pub const CO_ANH: &str = "size-24";

/// Một ảnh để hiện: địa chỉ ảnh, tên (chữ thay ảnh, chú thích khi phóng to), nhãn phụ tùy chọn
/// (ví dụ "chờ tải lên Drive", hiện ở mép dưới ảnh nhỏ và dưới ảnh lớn).
#[derive(Clone, Debug, PartialEq)]
pub struct AnhMuc {
    pub url: String,
    pub ten: String,
    pub nhan: Option<String>,
}

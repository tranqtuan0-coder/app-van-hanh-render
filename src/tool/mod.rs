//! TOOL HỖ TRỢ: các công cụ không dùng hằng ngày. Mỗi công cụ một mục con ở menu trái, chỉ dùng trên máy tính, ai được cấp
//! quyền mới thấy, không có thẻ ở Trang chủ. Phần đã chốt: `docs/giao-dien/tool-ho-tro.md`.
//!
//! - Chuyển đổi dữ liệu (`/tool/chuyen-doi`): đọc nhiều nguồn, so sánh, điền, lịch sử. Phần xử lý ở `server/chuyen_doi`.
//! - Dữ liệu chung (không có trên menu, `/tool/du-lieu-chung`): So sánh nguồn, Lịch sử, Đồng bộ lại. Phần xử lý ở `server/du_lieu_chung`.
//! - Chèn ảnh vào ô (`/tool/chen-anh`): ghi ảnh vào ô của file Excel trên Google Drive hoặc trong máy. Phần xử lý ở `server/chen_anh`,
//!   ghép ảnh với dòng ở `ghep_anh.rs`.
//! - Đổi ID thiết bị (`/tool/doi-ma`): đổi ID, tên hàng loạt, nhớ ID cũ, trả lại như cũ. Phần xử lý ở `server/doi_ma`.
//! - Tạo mã QR code (`/tool/ma-qr`, `/tool/lich-su-ma-qr`): mẫu, danh sách mã, in tem, lịch sử. Phần xử lý ở `server/ma_qr`;
//!   form tự tạo: `kieu_form.rs`, `quet.rs` (mở, gửi khi quét), `server/ma_qr/form*.rs`;
//!   trang mở ra khi quét (`/q/<mẫu>?m=<mã>`) thuộc phần lõi: `pages/quet_qr.rs`, `api/quet_qr.rs`.

pub mod api;
pub mod ghep_anh;
pub mod doc_qr;
pub mod kieu;
pub mod kieu_chen_anh;
pub mod kieu_doi_ma;
pub mod kieu_form;
pub mod kieu_qr;
pub mod quet;
mod giao_dien;

pub mod pages {
    pub use super::giao_dien::{chen_anh::ChenAnhPage, chuyen_doi::ChuyenDoiPage, doi_ma::DoiMaPage, ma_qr::{LichSuMaQrPage, MaQrPage}, quet_ma::QuetMaPage, DuLieuChungPage};
}

pub mod ui {
    pub use super::giao_dien::ma_qr::DienForm;
    pub use super::giao_dien::sua_muc::{FormMuc, XoaMuc};
    pub use super::giao_dien::{href_muc, href_trung, HREF};
}

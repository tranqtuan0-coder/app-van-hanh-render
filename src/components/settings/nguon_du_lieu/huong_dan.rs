//! "Hướng dẫn cài đặt" của một nhóm nguồn: 6 bước + lưu ý riêng. Email để chia sẻ ghi ở dòng nguồn, không ghi ở đây.

use leptos::prelude::*;
use crate::api::sheet_sources::{la_the, VAT_TU, VT_KIEM_KE, VT_NHAP_XUAT};
use crate::nang_luong::cot::la_nang_luong;

/// Cột tiêu đề cho từng loại: (tên tiêu đề, bắt buộc). Khớp `server::sheet_sync::parse` (test bên dưới so sánh).
/// Viết lại ở đây vì WASM không dùng được module `server`.
pub(super) const EQUIPMENT_COLUMNS: &[(&str, bool)] = &[
    ("ID THIẾT BỊ", true),
    ("NHÓM THIẾT BỊ", false),
    ("LOẠI", false),
    ("MÃ THIẾT BỊ", false),
    ("TÊN THIẾT BỊ", true),
    ("VỊ TRÍ", false),
    ("MODEL", false),
    ("TẦN SUẤT BẢO TRÌ", false),
];

pub(super) const MAINTENANCE_COLUMNS: &[(&str, bool)] = &[
    ("NGÀY BẢO TRÌ", true),
    ("ID THIẾT BỊ", true),
    ("NHÓM THIẾT BỊ", false),
    ("LOẠI", false),
    ("TÊN THIẾT BỊ", false),
    ("VỊ TRÍ", false),
    ("HÌNH THỨC", false),
    ("NỘI DUNG BẢO TRÌ", false),
    ("HÌNH ẢNH", false),
    ("NGƯỜI THỰC HIỆN", false),
    ("NGƯỜI HỖ TRỢ", false),
    ("GHI CHÚ", false),
];

pub(super) const REPAIR_COLUMNS: &[(&str, bool)] = &[
    ("NGÀY GHI NHẬN", true),
    ("NGÀY BẮT ĐẦU SỬA CHỮA", false),
    ("NGÀY HOÀN THÀNH SỬA CHỮA", false),
    ("ID THIẾT BỊ", true),
    ("TÊN THIẾT BỊ", true),
    ("VỊ TRÍ", false),
    ("TÌNH TRẠNG/ MÃ LỖI", true),
    ("NGUYÊN NHÂN", false),
    ("PHƯƠNG ÁN SỬA CHỮA", false),
    ("TÌNH TRẠNG SAU SỬA CHỮA", false),
    ("NGƯỜI NHẬP", false),
    ("NGƯỜI HỖ TRỢ", false),
    ("GHI CHÚ", false),
];

pub(super) fn columns_for(kind: &str) -> Vec<(&'static str, bool)> {
    match kind {
        "equipment" => EQUIPMENT_COLUMNS.to_vec(),
        "maintenance_log" => MAINTENANCE_COLUMNS.to_vec(),
        "repair_log" => REPAIR_COLUMNS.to_vec(),
        k => crate::nang_luong::cot::cot_cua(k),
    }
}

/// Các dòng "Lưu ý" riêng của từng nhóm.
fn notes_for(kind: &str) -> &'static [&'static str] {
    match kind {
        "equipment" => &[
            "Mỗi lần đồng bộ cập nhật theo cột ID THIẾT BỊ: thiết bị có ID mới được thêm, ID đã có được cập nhật.",
            "Tần suất bảo trì ghi dạng \"6 tháng\", \"1 năm\" hoặc \"Không áp dụng\".",
        ],
        "maintenance_log" => &[
            "Dòng có ID THIẾT BỊ chưa có trong danh sách thiết bị sẽ bị bỏ qua, nên đồng bộ Danh sách thiết bị trước.",
            "Cột HÌNH ẢNH nhận đường link ảnh; mỗi dòng một lần bảo trì.",
        ],
        "repair_log" => &[
            "Dòng có ID THIẾT BỊ chưa có trong danh sách thiết bị sẽ bị bỏ qua, nên đồng bộ Danh sách thiết bị trước.",
            "Ngày ghi nhận là ngày phát hiện hỏng; ngày bắt đầu và ngày hoàn thành có thể để trống khi chưa sửa xong.",
        ],
        k if la_nang_luong(k) => &[
            "Mỗi ngày một dòng. Ứng dụng lấy các cột tổng có sẵn trong Sheet, không tự tính lại.",
            "Ngày không hợp lệ thì dòng đó không được đồng bộ. Thiếu tổng thì vẫn đồng bộ, Tổng quan không tính ngày đó.",
            "Dòng đã xóa khỏi Sheet thì lần đồng bộ sau cũng xóa khỏi ứng dụng.",
        ],
        VAT_TU | VT_KIEM_KE | VT_NHAP_XUAT => &[
            "Mã chưa có thì thêm vật tư mới. Mã đã có thì chỉ điền ô còn trống, không đè số liệu đã sửa trong app, không xóa vật tư.",
            "Lượt nhập, xuất, kiểm kê lấy đúng như Sheet: dòng xóa khỏi Sheet thì lần đồng bộ sau cũng xóa khỏi app. Lượt nhập trong app không bị đụng tới.",
            "Dòng thiếu mã, số lượng, kho, ngày hoặc một mã có hai tên thì không đưa vào, xem lý do ở \"Chi tiết lỗi\".",
        ],
        k if la_the(k) => &[
            "Dòng lấy từ Sheet chỉ sửa được trên Sheet. Dòng xóa khỏi Sheet thì lần đồng bộ sau cũng xóa khỏi app. Dòng nhập trong app không bị đụng tới.",
            "Ô không đọc được (chữ ở ô số, ngày sai) thì để trống và ghi ở \"Chi tiết lỗi\".",
        ],
        _ => &[
            "Khi thêm nguồn, chọn cột nào là ngày, giờ, sự kiện, số khách, sảnh.",
            "Dòng không có ngày hợp lệ (ví dụ dòng tiêu đề) được bỏ qua. Mỗi lần đồng bộ thay toàn bộ lịch Banquet bằng nội dung sheet.",
        ],
    }
}

/// Bước 2: (quyền cần cấp, đuôi giải thích). Lịch Banquet chỉ đọc nên cấp Người xem; các nhóm khác còn ghi lại vào sheet.
fn share_step(kind: &str) -> (&'static str, Option<&'static str>) {
    match kind {
        VT_KIEM_KE | VT_NHAP_XUAT => ("Người xem", None),
        k if k == "banquet" || la_the(k) => ("Người xem", None),
        _ => ("Người chỉnh sửa", Some(" (ứng dụng đọc và ghi vào sheet)")),
    }
}

/// Hướng dẫn cài đặt một nhóm.
#[component]
pub(super) fn HuongDan(kind: &'static str) -> impl IntoView {
    let columns = columns_for(kind);
    let vat_tu = match kind {
        VAT_TU => Some(("Mã · Tên", "Quy cách · Nhóm · Đơn vị tính · Ghi chú")),
        VT_KIEM_KE => Some(("Mã · Tên · Số đếm · Ngày · Kho", "Tình trạng · Người · Ghi chú")),
        VT_NHAP_XUAT => Some(("Mã · Ngày · Kho · SL nhập, SL xuất (hoặc Số lượng, tên tab có chữ Nhập, Xuất)", "Dùng cho · Người · Ghi chú")),
        _ => None,
    };
    let step1 = if let Some((can, them)) = vat_tu {
        view! {
            <span>
                "Mỗi tab có một hàng tiêu đề. Tên cột khác cũng được, chọn cột khi thêm nguồn."
                <span class="mt-1 block"><b class="text-white">"Bắt buộc: "</b>{can}</span>
                <span class="mt-1 block"><b class="text-white">"Không bắt buộc: "</b>{them}</span>
            </span>
        }
        .into_any()
    } else if la_the(kind) {
        view! { <span>"Mỗi tab có một hàng tiêu đề, tên cột trùng tên ô của thẻ (xem \"Các ô\" bên dưới; không phân biệt hoa thường)."</span> }.into_any()
    } else if columns.is_empty() {
        view! { <span>"Mở file Google Sheet lịch Banquet; các cột C đến G chứa ngày, giờ, sự kiện, số khách, sảnh (xem Lưu ý)."</span> }.into_any()
    } else {
        let join = |required: bool| {
            columns.iter().filter(|(_, r)| *r == required).map(|(h, _)| *h).collect::<Vec<_>>().join(" · ")
        };
        let optional = join(false);
        view! {
            <span>
                "Mỗi sheet có một hàng tiêu đề chứa các cột sau (tên không phân biệt hoa thường)."
                <span class="mt-1 block"><b class="text-white">"Bắt buộc: "</b>{join(true)}</span>
                {(!optional.is_empty()).then(|| view! { <span class="mt-1 block"><b class="text-white">"Không bắt buộc: "</b>{optional}</span> })}
            </span>
        }
        .into_any()
    };
    let (role, role_note) = share_step(kind);
    let share = view! {
        <span>
            "Mở sheet → Chia sẻ → thêm email ghi ở dòng nguồn (email của khóa mà ứng dụng đang dùng, đổi khóa ở tab Kết nối thì email đổi theo), quyền "
            <b class="text-white">{role}</b>{role_note}"."
        </span>
    };
    let notes = notes_for(kind).iter().map(|n| view! { <li>{*n}</li> }).collect_view();
    view! {
        <div class="mb-3 rounded-2xl border border-white/10 bg-slate-900/60 p-4 text-sm text-slate-300" data-testid="huong-dan">
            <ol class="list-decimal space-y-2 pl-5">
                <li><b class="text-white">"Chuẩn bị sheet. "</b>{step1}</li>
                <li><b class="text-white">"Chia sẻ sheet cho tài khoản dịch vụ. "</b>{share}</li>
                <li><b class="text-white">"Thêm nguồn. "</b>"Bấm \"+ Thêm nguồn\" ở nhóm này, dán ID hoặc nguyên đường link của file, ghi tên tab (hoặc A:Z) và số hàng tiêu đề."</li>
                <li><b class="text-white">"Kiểm tra. "</b>"Bấm \"Kiểm tra kết nối\" để chắc ứng dụng đọc được sheet và thấy đủ cột."</li>
                <li><b class="text-white">"Đồng bộ lần đầu. "</b>"Bấm \"Kiểm tra dữ liệu\" để app đọc Sheet và so với dữ liệu đang có; Sheet có dữ liệu mới thì nút \"Đồng bộ app\" sáng. Bấm \"Đồng bộ app\", xem trước dữ liệu rồi xác nhận để lưu vào ứng dụng."</li>
                <li><b class="text-white">"Tự đồng bộ. "</b>"Chọn chu kỳ ở cột Tự đồng bộ nếu muốn ứng dụng tự cập nhật; để Tắt thì chỉ đồng bộ khi bấm."</li>
            </ol>
            <p class="mt-3 text-xs font-semibold uppercase tracking-wide text-slate-400">"Lưu ý"</p>
            <ul class="mt-1 list-disc space-y-1 pl-5 text-xs text-slate-400">{notes}</ul>
        </div>
    }
}

#[cfg(all(test, feature = "ssr"))]
mod tests {
    use super::*;
    use crate::server::sheet_sync::parse::{expected_headers, Kind};

    /// Loại nguồn nào ghi ngược thì hướng dẫn phải xin quyền Người chỉnh sửa.
    #[test]
    fn quyen_khop_voi_ghi_nguoc() {
        for kind in ["equipment", "maintenance_log", "repair_log", "energy_dien", "energy_nuoc_cap", "banquet", "vat_tu", "tt3"] {
            assert_eq!(share_step(kind).0 == "Người chỉnh sửa", crate::server::ghi_sheet::co_ghi(kind), "{kind}");
        }
    }

    #[test]
    fn columns_match_parser() {
        for (name, kind) in [("equipment", Kind::Equipment), ("maintenance_log", Kind::MaintenanceLog), ("repair_log", Kind::RepairLog)] {
            assert_eq!(columns_for(name), expected_headers(kind), "kind {name}");
        }
    }
}

#[cfg(test)]
mod share_tests {
    use super::*;

    #[test]
    fn share_step_text() {
        assert_eq!(share_step("banquet"), ("Người xem", None));
        for kind in ["equipment", "maintenance_log", "repair_log", "energy_dien", "energy_nuoc_cap"] {
            assert_eq!(share_step(kind), ("Người chỉnh sửa", Some(" (ứng dụng đọc và ghi vào sheet)")), "{kind}");
        }
    }
}

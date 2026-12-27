use super::icons::IconKind;

/// A main menu entry (top row under the header).
#[derive(Clone, Copy)]
pub struct Section {
    pub label: &'static str,
    pub href: &'static str,
    pub admin_only: bool,
    /// App sở hữu mục này (ẩn khi app tắt hoặc người dùng không có quyền). `None` = phần lõi.
    pub app: Option<&'static str>,
    /// Biểu tượng trên thanh menu dưới cùng (điện thoại).
    pub icon: IconKind,
}

/// Main menu. Edit labels here; do not change `href`.
/// Ứng dụng có mục "Tổng quan" thì luôn mở Tổng quan trước (người dùng chốt 24/12/2026).
pub const SECTIONS: [Section; 10] = [
    Section { label: "TRANG CHỦ", href: "/", admin_only: false, app: None, icon: IconKind::Home },
    Section { label: "BẢO TRÌ", href: "/bao-tri/tong-quan", admin_only: false, app: Some("maintenance"), icon: IconKind::Equipment },
    // Thẻ chính riêng (báo sửa thiết bị/cơ sở vật chất, xử lý, kết quả), trang riêng /sua-chua; tên hiển thị = hằng số SUACHUA_NAME.
    Section { label: crate::apps::SUACHUA_NAME, href: "/sua-chua/tong-quan", admin_only: false, app: Some("suachua"), icon: IconKind::Wrench },
    // LỊCH TIỆC thay cho hai mục LỊCH và BANQUET cũ: bên trong có hai thẻ Lịch Tháng (Google Sheet) và Lịch Tuần (mail BEO).
    Section { label: "LỊCH TIỆC", href: "/events/tong-quan", admin_only: false, app: Some("events"), icon: IconKind::CalendarMonth },
    Section { label: "HỒ SƠ", href: "/ho-so/tong-quan", admin_only: false, app: Some("hoso"), icon: IconKind::Folder },
    Section { label: "NĂNG LƯỢNG", href: "/nang-luong/tong-quan", admin_only: false, app: Some("nangluong"), icon: IconKind::Energy },
    Section { label: "VẬT TƯ", href: "/vat-tu/tong-quan", admin_only: false, app: Some("vattu"), icon: IconKind::Box },
    Section { label: "BÁO CÁO", href: "/bao-cao", admin_only: false, app: Some("baocao"), icon: IconKind::Chart },
    // Không có thẻ ở Trang chủ, chỉ hiện trên máy tính (xem `CHI_MAY_TINH`)
    Section { label: "TOOL HỖ TRỢ", href: "/tool/chuyen-doi", admin_only: false, app: Some("tool"), icon: IconKind::Dashboard },
    // Cài đặt (phần lõi, luôn có). Mọi người thấy mục này; mục con theo vai trò (xem `sub_items_for`).
    Section { label: "CÀI ĐẶT", href: "/settings", admin_only: false, app: None, icon: IconKind::Settings },
];

/// Ứng dụng chỉ dùng trên máy tính: điện thoại không hiện trên menu.
pub const CHI_MAY_TINH: &str = "tool";

/// Khóa các ứng dụng có thẻ, theo thứ tự mặc định. Mỗi người đổi được thứ tự của mình (Tài khoản của tôi › Thứ tự thẻ).
pub const CARD_KEYS: [&str; 7] = ["maintenance", "suachua", "events", "hoso", "nangluong", "vattu", "baocao"];

/// Khóa mọi thẻ: thẻ trong code rồi đến thẻ tự tạo (Cài đặt dữ liệu › Thêm thẻ).
pub fn card_keys() -> Vec<&'static str> {
    CARD_KEYS.into_iter().chain(crate::giao_dien::dang().the_moi.iter().filter_map(|t| crate::apps::find(&t.khoa)).map(|a| a.key)).collect()
}

/// Mọi mục chính: `SECTIONS` rồi đến các thẻ tự tạo (vị trí từ `SECTIONS.len()`). Thứ tự hiện do `order_sections` xếp.
pub fn sections() -> Vec<Section> {
    let moi = crate::giao_dien::dang().the_moi.iter().filter_map(|t| crate::apps::find(&t.khoa)).collect::<Vec<_>>();
    let moi = moi.into_iter().map(|a| Section { label: crate::giao_dien::hoa(a.name), href: a.href, admin_only: false, app: Some(a.key), icon: IconKind::Dashboard });
    SECTIONS.into_iter().chain(moi).collect()
}

/// Mục con của một thẻ tự tạo.
fn muc_moi(khoa: &str) -> &'static [SubItem] {
    use std::sync::{LazyLock, Mutex};
    static DA_CO: LazyLock<Mutex<Vec<&'static [SubItem]>>> = LazyLock::new(Default::default);
    let g = crate::giao_dien::dang();
    let Some(t) = g.the_moi.iter().find(|t| t.khoa == khoa) else { return &[] };
    let giu = crate::giao_dien::giu;
    let muc = [("Tổng quan".to_string(), "/tong-quan"), (format!("Danh sách {}", t.goi), ""), (format!("Nhập {}", t.goi), "/nhap")]
        .map(|(ten, duoi)| SubItem { label: giu(&ten), href: giu(&format!("/the/{khoa}{duoi}")) });
    let mut ds = DA_CO.lock().unwrap_or_else(|e| e.into_inner());
    if let Some(c) = ds.iter().find(|c| c.iter().zip(&muc).all(|(a, b)| a.href == b.href && a.label == b.label)) {
        return c;
    }
    let c: &'static [SubItem] = Box::leak(Box::new(muc));
    ds.push(c);
    c
}

/// Tên thẻ như trên Trang chủ và menu, theo tên Admin đã đặt ở Cài đặt giao diện.
pub fn card_name(key: &'static str) -> &'static str {
    crate::giao_dien::ten_rieng(key).unwrap_or_else(|| card_name_goc(key))
}

/// Tên thẻ mặc định (tên trong `apps.rs` dài hơn: "Bảo trì thiết bị", "Hồ sơ kỹ thuật").
pub fn card_name_goc(key: &'static str) -> &'static str {
    match key {
        "maintenance" => "Bảo trì",
        "hoso" => "Hồ sơ",
        _ => crate::apps::find(key).map(|a| a.name).unwrap_or(key),
    }
}

/// Thứ tự thẻ của một người: các khóa đã lưu còn dùng, rồi đến các khóa chưa có trong bản lưu (ứng dụng mới thêm).
pub fn card_order(saved: &[String]) -> Vec<&'static str> {
    // Người chưa xếp thứ tự riêng thì theo thứ tự chung Admin đặt
    let chung = crate::giao_dien::dang();
    let saved = if saved.is_empty() { &chung.thu_tu } else { saved };
    let khoa = card_keys();
    let mut out: Vec<&'static str> = Vec::with_capacity(khoa.len());
    for s in saved {
        if let Some(k) = khoa.iter().find(|k| *k == s).filter(|k| !out.contains(k)) {
            out.push(k);
        }
    }
    out.extend(khoa.iter().filter(|k| !saved.iter().any(|s| s == *k)));
    out
}

/// Xếp các mục chính (vị trí trong `SECTIONS`) theo thứ tự thẻ: TRANG CHỦ luôn đầu, CÀI ĐẶT luôn cuối.
pub fn order_sections(mut sections: Vec<usize>, saved: &[String]) -> Vec<usize> {
    let order = card_order(saved);
    let muc = self::sections();
    sections.sort_by_key(|i| match muc[*i].app {
        Some(app) => 1 + order.iter().position(|k| *k == app).unwrap_or(order.len()),
        None if *i == SETTINGS_SECTION => usize::MAX,
        None => 0,
    });
    sections
}

impl Section {
    /// Chữ trên menu.
    pub fn ten(&self) -> &'static str {
        self.app.and_then(crate::giao_dien::ten_rieng).map_or(self.label, crate::giao_dien::hoa)
    }
}

/// Mục con của một thẻ (khóa trong `apps::APPS`).
pub fn muc_cua(app: &str) -> &'static [SubItem] {
    sub_items(sections().iter().position(|s| s.app == Some(app)))
}

/// Tên mặc định của một mục đổi tên được: mục con của các thẻ (không gồm Cài đặt).
pub fn muc_goc(href: &str) -> Option<&'static str> {
    card_keys().into_iter().flat_map(muc_cua).find(|m| m.href == href).map(|m| m.label)
}

/// Tiêu đề trang = tên mục trên menu, theo tên Admin đã đặt.
pub fn ten_trang(href: &str) -> &'static str {
    card_keys().into_iter().flat_map(muc_cua).find(|m| m.href == href).map(|m| m.ten()).unwrap_or_default()
}

impl SubItem {
    pub fn ten(&self) -> &'static str {
        crate::giao_dien::ten_muc(self.href, self.ten_chua_doi())
    }

    /// Tên khi mục chưa có tên riêng. Mục mang đúng tên thẻ thì đổi theo tên thẻ.
    pub fn ten_chua_doi(&self) -> &'static str {
        if self.href == "/sua-chua" { card_name("suachua") } else { self.label }
    }
}

pub struct SubItem {
    pub label: &'static str,
    pub href: &'static str,
}

/// Vị trí mục CÀI ĐẶT trong `SECTIONS` (mục cuối).
pub const SETTINGS_SECTION: usize = 9;

/// Sub menu shown under BẢO TRÌ.
pub const MAINTENANCE_SUB: [SubItem; 6] = [
    SubItem { label: "Tổng quan", href: "/bao-tri/tong-quan" },
    SubItem { label: "Danh sách thiết bị", href: "/equipment" },
    SubItem { label: "Kế hoạch năm", href: "/maintenance/annual" },
    SubItem { label: "Lịch bảo trì tháng", href: "/maintenance/monthly" },
    SubItem { label: "Lịch sử bảo trì", href: "/maintenance/history" },
    SubItem { label: "Lịch sử sửa chữa", href: "/maintenance/repairs" },
];

/// Sub menu shown under MAINTENANCE REQUIRED.
pub const SUACHUA_SUB: [SubItem; 2] = [
    SubItem { label: "Tổng quan", href: "/sua-chua/tong-quan" },
    SubItem { label: crate::apps::SUACHUA_NAME, href: "/sua-chua" },
];

/// Sub menu shown under LỊCH TIỆC.
pub const EVENTS_SUB: [SubItem; 4] = [
    SubItem { label: "Tổng quan", href: "/events/tong-quan" },
    SubItem { label: "Lịch tuần", href: "/events/week" },
    SubItem { label: "Lịch tháng", href: "/events" },
    SubItem { label: "CHECKS-CC-DC", href: "/events/checks-cc-dc" },
];

/// Sub menu shown under HỒ SƠ.
pub const HOSO_SUB: [SubItem; 3] = [
    SubItem { label: "Tổng quan", href: HOSO_OVERVIEW_HREF },
    SubItem { label: "Danh sách hồ sơ", href: "/ho-so" },
    SubItem { label: "Hướng dẫn vận hành", href: HOSO_GUIDE_HREF },
];

/// Sub menu shown under NĂNG LƯỢNG (thứ tự người dùng chốt 16/12/2026).
pub const NANGLUONG_SUB: [SubItem; 6] = [
    SubItem { label: "Tổng quan", href: "/nang-luong/tong-quan" },
    SubItem { label: "Điện", href: "/nang-luong/dien" },
    SubItem { label: "Nước thủy cục", href: "/nang-luong/nuoc-thuy-cuc" },
    SubItem { label: "Điện W Cafe", href: "/nang-luong/dien-w-cafe" },
    SubItem { label: "Nước thải", href: "/nang-luong/nuoc-thai" },
    SubItem { label: "Chỉ số điện tòa nhà", href: "/nang-luong/chi-so-dien-toa-nha" },
];

/// Sub menu shown under VẬT TƯ.
pub const VATTU_SUB: [SubItem; 4] = [
    SubItem { label: "Tổng quan", href: "/vat-tu/tong-quan" },
    SubItem { label: "Danh sách vật tư", href: "/vat-tu" },
    SubItem { label: "Nhập, xuất", href: "/vat-tu/nhap-xuat" },
    SubItem { label: "Kiểm kê", href: "/vat-tu/kiem-ke" },
];

/// Sub menu shown under BÁO CÁO.
pub const BAOCAO_SUB: [SubItem; 2] = [
    SubItem { label: "Danh sách báo cáo", href: "/bao-cao" },
    SubItem { label: "Tạo báo cáo", href: "/bao-cao/tao" },
];

/// Sub menu shown under TOOL HỖ TRỢ (mỗi công cụ một mục).
pub const TOOL_SUB: [SubItem; 5] = [
    SubItem { label: "Chuyển đổi dữ liệu", href: "/tool/chuyen-doi" },
    SubItem { label: "Đổi ID thiết bị", href: "/tool/doi-ma" },
    SubItem { label: "Tạo mã QR code", href: "/tool/ma-qr" },
    SubItem { label: "Lịch sử mã đã tạo", href: "/tool/lich-su-ma-qr" },
    SubItem { label: "Chèn ảnh vào ô", href: "/tool/chen-anh" },
];

pub const MY_DEPARTMENT_HREF: &str = "/my-department";
/// Trang Hướng dẫn vận hành nằm dưới `/ho-so`: mục "Danh sách hồ sơ" không sáng khi đang ở trang này.
pub const HOSO_GUIDE_HREF: &str = "/ho-so/huong-dan";
/// Trang Tổng quan Hồ sơ, cũng nằm dưới `/ho-so`.
pub const HOSO_OVERVIEW_HREF: &str = "/ho-so/tong-quan";

/// Menu items that are only active on exactly their own path, because a sibling item lives below them
/// (`/events` = Lịch tháng must not light up on `/events/week`).
const EXACT_SUB_HREFS: [&str; 2] = ["/events", "/sua-chua"];

/// Hàng menu con của CÀI ĐẶT cho ADMIN = các tab của trang Cài đặt. Tab được chọn theo `?tab=<khóa>` trên URL
/// nên đường dẫn mở thẳng được một tab, và menu trên máy tính lẫn thanh dưới điện thoại dùng chung danh sách này.
pub const SETTINGS_TABS: [SubItem; 4] = [
    SubItem { label: "Tài khoản của tôi", href: "/settings?tab=account" },
    SubItem { label: "Nhật ký hoạt động", href: "/settings?tab=audit" },
    SubItem { label: "Cài đặt dữ liệu", href: "/settings?tab=sources" },
    SubItem { label: "Cài đặt giao diện", href: "/settings?tab=apps" },
];

/// Menu con của CÀI ĐẶT cho người không phải ADMIN: chỉ "Tài khoản của tôi".
pub const MEMBER_SETTINGS_TABS: [SubItem; 1] = [SubItem { label: "Tài khoản của tôi", href: "/settings?tab=account" }];

/// Đường dẫn mục chính CÀI ĐẶT: ADMIN vào tab mặc định, người khác vào thẻ tài khoản.
pub fn settings_href(admin: bool) -> &'static str {
    if admin { "/settings" } else { "/settings?tab=account" }
}

/// Tab đang chọn sau khi áp quyền: người không phải ADMIN luôn ở tab `account`.
pub fn effective_tab(tab: Option<String>, admin: bool) -> Option<String> {
    if admin { tab } else { Some("account".to_string()) }
}

/// Tab mặc định khi URL không có `?tab=` hoặc khóa không hợp lệ.
pub const DEFAULT_SETTINGS_TAB: &str = "account";

/// Hai phần nằm trong trang "Tài khoản của tôi" của ADMIN: có đường dẫn riêng, không có mục riêng ở menu.
pub const ACCOUNT_PARTS: [&str; 2] = ["users", "departments"];

/// Khóa tab hợp lệ (một trong `SETTINGS_TABS`, `ACCOUNT_PARTS`), hoặc tab mặc định.
pub fn settings_tab_key(tab: Option<&str>) -> &'static str {
    SETTINGS_TABS
        .iter()
        .filter_map(|t| t.href.split_once("?tab=").map(|(_, k)| k))
        .chain(ACCOUNT_PARTS)
        .find(|k| Some(*k) == tab)
        .unwrap_or(DEFAULT_SETTINGS_TAB)
}

/// Mục con chỉ được coi là "trang hiện tại" (aria-current) khi đúng đường dẫn của nó (xem `EXACT_SUB_HREFS`).
pub fn sub_item_exact(it: &SubItem) -> bool {
    EXACT_SUB_HREFS.contains(&it.href) || it.href.starts_with("/the/") || it.href == "/ho-so" || it.href == "/vat-tu" || it.href == "/bao-cao"
}

/// Mục con có đang được chọn không. Mục dạng `/settings?tab=...` so cả khóa tab; mục thường chỉ so đường dẫn.
pub fn sub_item_active(path: &str, tab: Option<&str>, it: &SubItem) -> bool {
    match it.href.split_once("?tab=") {
        // Trang "Bộ phận của tôi" (trưởng bộ phận) cũng là một phần của "Tài khoản của tôi"
        Some((_, "account")) if is_active(path, MY_DEPARTMENT_HREF) => true,
        Some((base, key)) => {
            let tab = settings_tab_key(tab);
            path.trim_end_matches('/') == base && (tab == key || (key == "account" && ACCOUNT_PARTS.contains(&tab)))
        }
        None if EXACT_SUB_HREFS.contains(&it.href) || it.href.starts_with("/the/") => path.trim_end_matches('/') == it.href,
        None if it.href == "/ho-so" => is_active(path, it.href) && !is_active(path, HOSO_GUIDE_HREF) && !is_active(path, HOSO_OVERVIEW_HREF),
        // Chi tiết một vật tư nằm dưới `/vat-tu`, thuộc mục "Danh sách vật tư"
        None if it.href == "/vat-tu" => is_active(path, it.href) && !VATTU_SUB.iter().any(|s| s.href != "/vat-tu" && is_active(path, s.href)),
        // Xem một báo cáo nằm dưới `/bao-cao`, thuộc mục "Danh sách báo cáo"
        None if it.href == "/bao-cao" => is_active(path, it.href) && !is_active(path, "/bao-cao/tao"),
        None => is_active(path, it.href),
    }
}

/// Index into `SECTIONS` of the area a path belongs to (None for /login etc.).
pub fn active_section(path: &str) -> Option<usize> {
    let p = path.trim_end_matches('/');
    let p = if p.is_empty() { "/" } else { p };
    if p == "/" {
        return Some(0);
    }
    if let Some(khoa) = crate::apps::the_moi_cua(p) {
        return sections().iter().position(|s| s.app == Some(khoa));
    }
    if is_active(p, "/events/admin") || is_active(p, "/settings") || is_active(p, MY_DEPARTMENT_HREF) {
        return Some(SETTINGS_SECTION);
    }
    if is_active(p, "/ho-so") {
        return Some(4);
    }
    if is_active(p, "/nang-luong") {
        return Some(5);
    }
    if is_active(p, "/vat-tu") {
        return Some(6);
    }
    if is_active(p, "/bao-cao") {
        return Some(7);
    }
    if is_active(p, "/tool") {
        return Some(8);
    }
    if is_active(p, "/events") {
        return Some(3);
    }
    // Trang cũ /maintenance/facility-repairs chuyển hướng sang /sua-chua
    if is_active(p, "/sua-chua") || is_active(p, "/maintenance/facility-repairs") {
        return Some(2);
    }
    if ["/bao-tri", "/dashboard", "/equipment", "/maintenance", "/import-export"]
        .iter()
        .any(|h| is_active(p, h))
    {
        return Some(1);
    }
    None
}

/// Sub menu entries for a section index (empty when the section has none).
pub fn sub_items(section: Option<usize>) -> &'static [SubItem] {
    match section {
        Some(1) => &MAINTENANCE_SUB,
        Some(2) => &SUACHUA_SUB,
        Some(3) => &EVENTS_SUB,
        Some(4) => &HOSO_SUB,
        Some(5) => &NANGLUONG_SUB,
        Some(6) => &VATTU_SUB,
        Some(7) => &BAOCAO_SUB,
        Some(8) => &TOOL_SUB,
        Some(SETTINGS_SECTION) => &SETTINGS_TABS,
        Some(i) if i >= SECTIONS.len() => sections().get(i).and_then(|s| s.app).map_or(&[], muc_moi),
        _ => &[],
    }
}

/// Như `sub_items` nhưng CÀI ĐẶT chọn danh sách theo vai trò.
pub fn sub_items_for(section: Option<usize>, admin: bool) -> &'static [SubItem] {
    match section {
        Some(SETTINGS_SECTION) if !admin => &MEMBER_SETTINGS_TABS,
        s => sub_items(s),
    }
}

/// Mục nào đang được chọn: đúng đường dẫn, hoặc là trang con (ví dụ /equipment/ABC).
pub fn is_active(current: &str, href: &str) -> bool {
    current == href || current.starts_with(&format!("{href}/"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn card_order_keeps_saved_order_and_adds_missing() {
        let v = |l: &[&str]| l.iter().map(|s| s.to_string()).collect::<Vec<_>>();
        assert_eq!(card_order(&[]), CARD_KEYS);
        assert_eq!(card_order(&v(&["events", "xyz", "events", "maintenance"])), ["events", "maintenance", "suachua", "hoso", "nangluong", "vattu", "baocao"]);
        assert_eq!(order_sections((0..10).collect(), &[]), [0, 1, 2, 3, 4, 5, 6, 7, 8, 9]);
        assert_eq!(order_sections(vec![0, 1, 3, 5, 6, 7, 8], &v(&["nangluong", "events"])), [0, 5, 3, 1, 6, 7, 8]);
        let apps: Vec<_> = SECTIONS.iter().filter_map(|s| s.app).filter(|a| *a != CHI_MAY_TINH).collect();
        assert_eq!(apps, CARD_KEYS);
    }

    #[test]
    fn active_section_by_path() {
        assert_eq!(active_section("/"), Some(0));
        for p in ["/bao-tri/tong-quan", "/dashboard", "/dashboard/", "/equipment", "/equipment/A01", "/maintenance/annual", "/import-export"] {
            assert_eq!(active_section(p), Some(1), "{p}");
        }
        for p in ["/sua-chua", "/sua-chua/", "/maintenance/facility-repairs"] {
            assert_eq!(active_section(p), Some(2), "{p}");
        }
        for p in ["/events", "/events/week", "/events/12", "/events/12/stage"] {
            assert_eq!(active_section(p), Some(3), "{p}");
        }
        for p in ["/ho-so", "/ho-so/8", "/ho-so/r12"] {
            assert_eq!(active_section(p), Some(4), "{p}");
        }
        for p in ["/tool/chuyen-doi", "/tool/doi-ma", "/tool/chen-anh", "/tool/ma-qr", "/tool/lich-su-ma-qr"] {
            assert_eq!(active_section(p), Some(8), "{p}");
        }
        for (p, i) in [("/bao-cao", 0), ("/bao-cao/6f1c", 0), ("/bao-cao/tao", 1)] {
            assert_eq!(active_section(p), Some(7), "{p}");
            let sang: Vec<usize> = (0..BAOCAO_SUB.len()).filter(|k| sub_item_active(p, None, &BAOCAO_SUB[*k])).collect();
            assert_eq!(sang, [i], "{p}");
        }
        // Chi tiết một vật tư thuộc mục "Danh sách vật tư"; mỗi trang sáng đúng một mục
        for (p, i) in [("/vat-tu/tong-quan", 0), ("/vat-tu", 1), ("/vat-tu/6f1c", 1), ("/vat-tu/nhap-xuat", 2), ("/vat-tu/kiem-ke", 3)] {
            assert_eq!(active_section(p), Some(6), "{p}");
            assert_eq!((0..4).filter(|k| sub_item_active(p, None, &VATTU_SUB[*k])).collect::<Vec<_>>(), [i], "{p}");
        }
        assert_eq!(active_section("/events/admin"), Some(SETTINGS_SECTION));
        assert_eq!(active_section("/settings"), Some(SETTINGS_SECTION));
        for p in ["/login", "/change-password", "/xyz", "/overview"] {
            assert_eq!(active_section(p), None, "{p}");
        }
    }

    #[test]
    fn settings_tab_selection() {
        assert_eq!(settings_tab_key(None), "account");
        assert_eq!(settings_tab_key(Some("users")), "users");
        assert_eq!(settings_tab_key(Some("sources")), "sources");
        assert_eq!(settings_tab_key(Some("khong-co")), "account");
        assert_eq!(settings_tab_key(Some("exports")), "account");
        assert_eq!(settings_tab_key(Some("logins")), "account");
        let sources = SETTINGS_TABS.iter().find(|t| t.href.ends_with("tab=sources")).unwrap();
        assert!(sub_item_active("/settings", Some("sources"), sources));
        assert!(!sub_item_active("/settings", None, sources));
        for tab in [None, Some("users"), Some("departments")] {
            assert!(sub_item_active("/settings", tab, &SETTINGS_TABS[0]), "{tab:?}");
            assert!(!sub_item_active("/settings", tab, &SETTINGS_TABS[1]), "{tab:?}");
        }
        assert!(sub_item_active("/my-department", None, &SETTINGS_TABS[0]));
        assert_eq!(active_section("/my-department"), Some(SETTINGS_SECTION));
        assert!(!sub_item_active("/bao-tri/tong-quan", Some("sources"), sources));
        assert!(SETTINGS_TABS.iter().all(|t| !sub_item_active("/settings/can-xu-ly", None, t)), "trang cài đặt ô Cần xử lý không tô mục con nào");
        assert_eq!(active_section("/settings/can-xu-ly"), Some(SETTINGS_SECTION));
        assert!(sub_item_active("/bao-tri/tong-quan", None, &MAINTENANCE_SUB[0]));
    }

    #[test]
    fn sub_menus() {
        assert_eq!(sub_items(Some(1)).len(), 6);
        let expected = [
            ("Tổng quan", "/bao-tri/tong-quan"),
            ("Danh sách thiết bị", "/equipment"),
            ("Kế hoạch năm", "/maintenance/annual"),
            ("Lịch bảo trì tháng", "/maintenance/monthly"),
            ("Lịch sử bảo trì", "/maintenance/history"),
            ("Lịch sử sửa chữa", "/maintenance/repairs"),
        ];
        for (s, (label, href)) in MAINTENANCE_SUB.iter().zip(expected) {
            assert_eq!((s.label, s.href), (label, href));
        }
        assert!(!MAINTENANCE_SUB.iter().any(|s| s.href == "/import-export"), "Nhập / Xuất đã bỏ khỏi menu");
        assert_eq!(SECTIONS[1].href, "/bao-tri/tong-quan");
        assert!(!MAINTENANCE_SUB.iter().any(|s| s.href.contains("facility")), "Sửa chữa đã thành thẻ chính");
        // CÀI ĐẶT: hàng menu con là các tab của /settings
        assert_eq!(SECTIONS[SETTINGS_SECTION].href, "/settings");
        let admin_tabs = [
            ("Tài khoản của tôi", "/settings?tab=account"),
            ("Nhật ký hoạt động", "/settings?tab=audit"),
            ("Cài đặt dữ liệu", "/settings?tab=sources"),
            ("Cài đặt giao diện", "/settings?tab=apps"),
        ];
        assert_eq!(sub_items(Some(SETTINGS_SECTION)).len(), 4);
        for (s, (label, href)) in SETTINGS_TABS.iter().zip(admin_tabs) {
            assert_eq!((s.label, s.href), (label, href));
        }
        for i in [Some(0), None] {
            assert!(sub_items(i).is_empty());
        }
        let hs: Vec<_> = sub_items(Some(4)).iter().map(|s| (s.label, s.href)).collect();
        let sc: Vec<_> = sub_items(Some(2)).iter().map(|s| (s.label, s.href)).collect();
        assert_eq!(sc, [("Tổng quan", "/sua-chua/tong-quan"), ("MAINTENANCE REQUIRED", "/sua-chua")]);
        assert_eq!(hs, [("Tổng quan", "/ho-so/tong-quan"), ("Danh sách hồ sơ", "/ho-so"), ("Hướng dẫn vận hành", "/ho-so/huong-dan")]);
        let ev: Vec<_> = sub_items(Some(3)).iter().map(|s| (s.label, s.href)).collect();
        assert_eq!(ev, [("Tổng quan", "/events/tong-quan"), ("Lịch tuần", "/events/week"), ("Lịch tháng", "/events"), ("CHECKS-CC-DC", "/events/checks-cc-dc")]);
        assert_eq!(SECTIONS[2].label, "MAINTENANCE REQUIRED");
        assert_eq!(SECTIONS[2].href, "/sua-chua/tong-quan");
        // Có Tổng quan thì Tổng quan đứng đầu, menu và thẻ Trang chủ đều mở nó
        for (i, s) in SECTIONS.iter().enumerate() {
            if let Some(tq) = sub_items(Some(i)).iter().find(|t| t.label == "Tổng quan") {
                assert_eq!((s.href, sub_items(Some(i))[0].href), (tq.href, tq.href), "{}", s.label);
                assert_eq!(s.app.and_then(crate::apps::find).map(|a| a.href), Some(tq.href), "{}", s.label);
            }
        }
        assert_eq!(SECTIONS[3].label, "LỊCH TIỆC");
        assert_eq!(SECTIONS[4].href, "/ho-so/tong-quan");
        assert!(!SECTIONS[SETTINGS_SECTION].admin_only);
        assert!(!SECTIONS[0].admin_only);
    }

    #[test]
    fn hoso_sub_menu_lights_exactly_one_item() {
        let (list, guide) = (&HOSO_SUB[1], &HOSO_SUB[2]);
        assert!(sub_item_active("/ho-so/tong-quan", None, &HOSO_SUB[0]) && !sub_item_active("/ho-so/tong-quan", None, list));
        assert!(sub_item_active("/sua-chua/tong-quan", None, &SUACHUA_SUB[0]) && !sub_item_active("/sua-chua/tong-quan", None, &SUACHUA_SUB[1]));
        for p in ["/ho-so", "/ho-so/8", "/ho-so/r12/xem/ABCDEFGHIJ"] {
            assert!(sub_item_active(p, None, list) && !sub_item_active(p, None, guide), "{p}");
        }
        for p in ["/ho-so/huong-dan", "/ho-so/huong-dan/xem/ABCDEFGHIJ"] {
            assert!(!sub_item_active(p, None, list) && sub_item_active(p, None, guide), "{p}");
            assert_eq!(active_section(p), Some(4), "{p}");
        }
    }

    #[test]
    fn energy_sub_menu_lights_exactly_one_item() {
        assert_eq!(SECTIONS[5].label, "NĂNG LƯỢNG");
        for it in &NANGLUONG_SUB {
            assert_eq!(active_section(it.href), Some(5), "{}", it.href);
            assert_eq!(NANGLUONG_SUB.iter().filter(|s| sub_item_active(it.href, None, s)).count(), 1, "{}", it.href);
        }
    }

    #[test]
    fn events_sub_menu_lights_exactly_one_item() {
        let (week, month) = (&EVENTS_SUB[1], &EVENTS_SUB[2]);
        assert!(sub_item_exact(month) && !sub_item_exact(week));
        assert!(!sub_item_exact(&MAINTENANCE_SUB[0]));
        assert!(sub_item_active("/events/week", None, week));
        assert!(!sub_item_active("/events/week", None, month));
        assert!(sub_item_active("/events", None, month));
        assert!(sub_item_active("/events/", None, month));
        assert!(!sub_item_active("/events", None, week));
        for p in ["/events/12", "/events/12/stage", "/events/12/xem-beo"] {
            assert!(!sub_item_active(p, None, week), "{p}");
            assert!(!sub_item_active(p, None, month), "{p}");
        }
    }

    #[test]
    fn member_settings_menu() {
        let m = sub_items_for(Some(SETTINGS_SECTION), false);
        assert_eq!(m.len(), 1);
        assert_eq!((m[0].label, m[0].href), ("Tài khoản của tôi", "/settings?tab=account"));
        assert_eq!(sub_items_for(Some(SETTINGS_SECTION), true).len(), 4);
        assert_eq!(sub_items_for(Some(1), false).len(), 6);
        assert_eq!(settings_href(false), "/settings?tab=account");
        assert_eq!(settings_href(true), "/settings");
        assert_eq!(effective_tab(Some("users".into()), false), Some("account".into()));
        assert_eq!(effective_tab(None, false), Some("account".into()));
        assert_eq!(effective_tab(Some("users".into()), true), Some("users".into()));
        assert!(sub_item_active("/settings", effective_tab(Some("users".into()), false).as_deref(), &MEMBER_SETTINGS_TABS[0]));
    }

    /// Danh sách thẻ tự tạo là trạng thái chung của tiến trình nên mọi điều cần kiểm nằm trong một test.
    #[test]
    fn the_tu_tao_ngang_hang_the_co_san() {
        use crate::giao_dien::{dang, dat, GiaoDien, TheMoi};
        let cu = (*dang()).clone();
        dat(GiaoDien { the_moi: vec![TheMoi { khoa: "tt900001".into(), ten: "Báo cáo ngày".into(), goi: "báo cáo".into() }], ..cu.clone() });
        let i = SECTIONS.len();
        assert_eq!(sections()[i].ten(), "BÁO CÁO NGÀY");
        assert_eq!(active_section("/the/tt900001/tong-quan"), Some(i));
        assert_eq!(active_section("/the/tt900002"), None, "thẻ không có");
        assert_eq!(sub_items(Some(i)).iter().map(|m| (m.label, m.href)).collect::<Vec<_>>(), [("Tổng quan", "/the/tt900001/tong-quan"), ("Danh sách báo cáo", "/the/tt900001"), ("Nhập báo cáo", "/the/tt900001/nhap")]);
        assert_eq!(sub_items(Some(i)).iter().filter(|m| sub_item_active("/the/tt900001", None, m)).count(), 1);
        // Trước TOOL HỖ TRỢ và CÀI ĐẶT, đổi thứ tự được như thẻ có sẵn
        assert_eq!(order_sections((0..=i).collect(), &[]), [0, 1, 2, 3, 4, 5, 6, 7, i, 8, 9]);
        assert_eq!(card_order(&["tt900001".into()])[0], "tt900001");
        assert_eq!((card_name("tt900001"), muc_goc("/the/tt900001/nhap")), ("Báo cáo ngày", Some("Nhập báo cáo")));
        // Quyền theo từng trang của thẻ
        use crate::apps::*;
        assert_eq!(app_for_path("/the/tt900001/xuat"), Some("tt900001"));
        for (p, f) in [("/tong-quan", "overview"), ("", "view"), ("/nhap", "nhap"), ("/xuat", "export"), ("/tep/x", "view")] {
            assert_eq!(feature_for_path(&format!("/the/tt900001{p}")), Some(format!("tt900001.{f}").as_str()));
        }
        assert_eq!(features_of("tt900001").count(), 5);
        assert!(find_feature("tt900002.view").is_none() && find("tt900002").is_none());
        assert!(dang().css().contains(".mau-tt900001{"));
        dat(cu);
    }
}

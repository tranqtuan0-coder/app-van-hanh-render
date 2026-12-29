//! Canh ranh giới của gói THẺ TỰ TẠO (`src/the_moi`).
//!
//! Mục đích: sửa hay thêm module khác (Bảo trì, Cài đặt, trang chủ...) không làm hỏng thẻ tự tạo, và ngược lại.
//! Test này chỉ đọc mã nguồn, không cần cơ sở dữ liệu. Test hỏng nghĩa là có chỗ đã với vào bên trong gói hoặc gói
//! đã bám thêm vào một module bên ngoài; hãy sửa cho đúng ranh giới, hoặc (nếu cố ý) cập nhật danh sách trắng dưới đây
//! và ghi lý do ở dòng thêm vào.
use std::fs;
use std::path::{Path, PathBuf};

/// Các "cửa" duy nhất mà module khác được dùng (khớp `src/the_moi/mod.rs`).
const DOORS: [&str; 6] = ["api", "pages", "ui", "http", "sync", "bao_cao"];

/// Phần còn lại của ứng dụng mà gói thẻ tự tạo được phép dùng (đường dẫn `crate::<nhóm>::<module>`).
/// Kết thúc bằng `::` = được dùng cả nhóm. Muốn bám thêm vào module khác phải thêm dòng ở đây, để việc đó là có chủ ý.
const ALLOWED_OUTWARD: [&str; 44] = [
    "api::ban_sao", // câu kết quả Kiểm tra dữ liệu, dùng chung
    // Nguồn Google Sheet ở Cài đặt dữ liệu, database giữ thẻ
    "api::sheet_sync",
    "server::databases",
    "server::nguon_chung",
    "server::sheet_sources",
    "server::sheet_sync",
    "server::the_nguon",
    "server::han_sua", // Người theo dõi sửa dòng của mình tới hết ngày hôm sau
    "api::auth",
    "api::equipment", // gợi ý thiết bị cho ô kiểu Thiết bị
    "api::export",
    "api::maintenance_overview", // số lấy từ Bảo trì
    "api::nhieu_bang",
    "apps::", // thẻ tự tạo là một app: khóa, quyền
    "browser::cuon_len_dau",
    "browser::hard_navigate",
    "components::anh",
    "components::format",
    "components::nav",
    "components::nhieu_bang",
    "components::ssr_once",
    "components::toast",
    "components::ui",
    "event_visual::api", // số lấy từ Lịch tiệc
    "giao_dien::", // tên, màu, danh sách thẻ tự tạo
    "ho_so::http", // tên file khi tải về
    "nang_luong::api", // số lấy từ Năng Lượng
    "server::apps",
    "server::auth",
    "server::auto_plan",
    "server::tien_do", // báo tiến độ khi chạy lâu
    "server::db",
    "server::doc_bang",
    "server::export",
    "server::ghi_sheet", // ghi thêm dòng vào cuối Google Sheet
    "server::giao_dien",
    "server::history",
    "server::nhieu_bang",
    "server::sheets",
    "server::sync_schedule",
    "server::the_tu_tao",
    "state::UserContext",
    "sua_chua::api", // số lấy từ MAINTENANCE REQUIRED
    "the_tu_tao::", // kiểu dữ liệu, mẫu, phép tính của chính thẻ tự tạo
];

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

fn rs_files(dir: &Path, out: &mut Vec<PathBuf>) {
    for e in fs::read_dir(dir).unwrap().flatten() {
        let p = e.path();
        if p.is_dir() {
            rs_files(&p, out);
        } else if p.extension().is_some_and(|x| x == "rs") {
            out.push(p);
        }
    }
}

/// Các dòng không phải chú thích của một file.
fn code_lines(path: &Path) -> Vec<(usize, String)> {
    fs::read_to_string(path)
        .unwrap()
        .lines()
        .enumerate()
        .filter(|(_, l)| !l.trim_start().starts_with("//"))
        .map(|(i, l)| (i + 1, l.to_string()))
        .collect()
}

fn is_ident(c: char) -> bool {
    c.is_ascii_alphanumeric() || c == '_'
}

/// Mọi tên đứng ngay sau `prefix` (ví dụ sau `the_moi::`); hiểu cả dạng nhóm `{a, b::c}`.
fn names_after(line: &str, prefix: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut rest = line;
    while let Some(i) = rest.find(prefix) {
        // phải là đầu một đường dẫn, không phải đuôi của tên khác (vd `my_the_moi::`)
        let before_ok = rest[..i].chars().last().map_or(true, |c| !is_ident(c));
        let after = &rest[i + prefix.len()..];
        if before_ok {
            if let Some(group) = after.strip_prefix('{') {
                let end = group.find('}').unwrap_or(group.len());
                for part in group[..end].split(',') {
                    let name: String = part.trim().chars().take_while(|c| is_ident(*c)).collect();
                    if !name.is_empty() {
                        out.push(name);
                    }
                }
            } else {
                let name: String = after.chars().take_while(|c| is_ident(*c)).collect();
                if !name.is_empty() {
                    out.push(name);
                }
            }
        }
        rest = after;
    }
    out
}

#[test]
fn the_package_exposes_only_its_doors() {
    let text = fs::read_to_string(root().join("src/the_moi/mod.rs")).unwrap();
    let mut pub_mods: Vec<String> = text
        .lines()
        .filter_map(|l| l.trim().strip_prefix("pub mod "))
        .map(|r| r.trim_end_matches([' ', '{', ';']).to_string())
        .collect();
    pub_mods.sort();
    let mut want: Vec<String> = DOORS.iter().map(|s| s.to_string()).collect();
    want.sort();
    assert_eq!(pub_mods, want, "src/the_moi/mod.rs chỉ được có `pub mod` của các cửa");
}

#[test]
fn outside_code_only_uses_the_doors() {
    let mut files = Vec::new();
    rs_files(&root().join("src"), &mut files);
    rs_files(&root().join("tests"), &mut files);
    let inside = root().join("src").join("the_moi");
    let me = root().join("tests").join("the_moi_isolation.rs");
    let mut problems = Vec::new();
    for f in files.iter().filter(|f| !f.starts_with(&inside) && **f != me) {
        for (n, line) in code_lines(f) {
            for name in names_after(&line, "crate::the_moi::").into_iter().chain(names_after(&line, "maintenance_dashboard::the_moi::")) {
                if !DOORS.contains(&name.as_str()) {
                    problems.push(format!(
                        "{}:{n}: dùng `the_moi::{name}`, chỉ được dùng các cửa {DOORS:?}",
                        f.strip_prefix(root()).unwrap().display()
                    ));
                }
            }
        }
    }
    assert!(problems.is_empty(), "\n{}", problems.join("\n"));
}

#[test]
fn the_package_only_depends_on_allowed_modules() {
    let mut files = Vec::new();
    rs_files(&root().join("src").join("the_moi"), &mut files);
    assert!(files.len() >= 8, "đọc được quá ít file của gói: {}", files.len());
    let mut problems = Vec::new();
    for f in &files {
        for (n, line) in code_lines(f) {
            let mut rest = line.as_str();
            while let Some(i) = rest.find("crate::") {
                let before_ok = rest[..i].chars().last().map_or(true, |c| !is_ident(c));
                let after = &rest[i + "crate::".len()..];
                rest = after;
                if !before_ok {
                    continue;
                }
                let group: String = after.chars().take_while(|c| is_ident(*c)).collect();
                if group == "the_moi" || group.is_empty() {
                    continue;
                }
                let tail = after[group.len()..].strip_prefix("::").unwrap_or("");
                for module in names_after(&format!("§{}", tail), "§") {
                    let key = format!("{group}::{module}");
                    if !ALLOWED_OUTWARD.iter().any(|a| *a == key || (a.ends_with("::") && key.starts_with(a))) {
                        problems.push(format!(
                            "{}:{n}: bám vào `crate::{key}` ngoài danh sách trắng",
                            f.strip_prefix(root()).unwrap().display()
                        ));
                    }
                }
            }
        }
    }
    assert!(problems.is_empty(), "\n{}", problems.join("\n"));
}

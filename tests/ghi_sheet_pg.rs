//! Ghi ngược lên Google Sheet với PostgreSQL thật và một Sheet giả trong bộ nhớ (làm đúng các lệnh batchUpdate app gửi).
//! Bỏ qua (pass) khi không có TEST_DATABASE_URL. Test TỰ XÓA và tạo lại schema `public` của database thử.
#![cfg(feature = "ssr")]

use std::sync::Mutex;

use chrono::{Duration, NaiveDate};
use maintenance_dashboard::api::equipment::EquipmentInput;
use maintenance_dashboard::api::ghi_sheet::LoaiViec;
use maintenance_dashboard::server::ghi_sheet::google::{Bang, NoiDung};
use maintenance_dashboard::server::ghi_sheet::{duyet, ghi, hang_cho};
use maintenance_dashboard::server::history::{self, NewEntry};
use maintenance_dashboard::server::sheet_sources::{self, SheetSourceRow};
use maintenance_dashboard::server::sheet_sync::db as sync;
use maintenance_dashboard::server::sheets::SheetError;
use maintenance_dashboard::server::{auto_plan, equipment};
use serde_json::Value;
use sqlx::postgres::PgPoolOptions;
use sqlx::types::Uuid;
use sqlx::PgPool;

struct Gia {
    o: Mutex<Vec<Vec<String>>>,
    lenh: Mutex<Vec<Value>>,
    /// Nhận lệnh nhưng trả lỗi mạng sau khi đã làm (mất câu trả lời giữa đường)
    mat_tra_loi: Mutex<bool>,
}

impl Gia {
    fn moi(d: &[&[&str]]) -> Self {
        Gia { o: Mutex::new(d.iter().map(|r| r.iter().map(|c| c.to_string()).collect()).collect()), lenh: Mutex::new(vec![]), mat_tra_loi: Mutex::new(false) }
    }
    fn bang(&self) -> Vec<Vec<String>> {
        self.o.lock().unwrap().iter().map(|r| r.iter().map(|c| if c.starts_with('=') { "CT".to_string() } else { c.clone() }).collect()).collect()
    }
    fn so_lenh(&self) -> usize {
        self.lenh.lock().unwrap().len()
    }
    fn dat(&self, dong: usize, cot: usize, v: &str) {
        self.o.lock().unwrap()[dong][cot] = v.to_string();
    }
    fn lam(&self, l: &Value) {
        let mut o = self.o.lock().unwrap();
        let n = |v: &Value| v.as_u64().unwrap() as usize;
        let (ten, x) = l.as_object().unwrap().iter().next().unwrap();
        match ten.as_str() {
            "updateCells" => {
                assert!(x["fields"].as_str().unwrap().starts_with("userEnteredValue"));
                let (r, c) = (n(&x["start"]["rowIndex"]), n(&x["start"]["columnIndex"]));
                let v = &x["rows"][0]["values"][0]["userEnteredValue"];
                let t = match v["numberValue"].as_i64() {
                    Some(k) => (NaiveDate::from_ymd_opt(1899, 12, 30).unwrap() + Duration::days(k)).format("%d/%m/%Y").to_string(),
                    None => v["stringValue"].as_str().unwrap_or("").to_string(),
                };
                if o[r].len() <= c {
                    o[r].resize(c + 1, String::new());
                }
                o[r][c] = t;
            }
            "insertDimension" => o.insert(n(&x["range"]["startIndex"]), vec![]),
            "appendDimension" => (0..n(&x["length"])).for_each(|_| o.push(vec![])),
            "deleteDimension" => {
                o.remove(n(&x["range"]["startIndex"]));
            }
            "copyPaste" => {
                let c = n(&x["source"]["startColumnIndex"]);
                let v = o[n(&x["source"]["startRowIndex"])][c].clone();
                let r = n(&x["destination"]["startRowIndex"]);
                if o[r].len() <= c {
                    o[r].resize(c + 1, String::new());
                }
                o[r][c] = v;
            }
            k => panic!("lệnh lạ {k}"),
        }
    }
}

impl Bang for Gia {
    async fn doc(&self) -> Result<NoiDung, SheetError> {
        let ct = self.o.lock().unwrap().iter().map(|r| r.iter().map(|c| if c.starts_with('=') { c.clone() } else { String::new() }).collect()).collect();
        Ok(NoiDung { chu: self.bang(), cong_thuc: ct, ..Default::default() })
    }
    async fn tab(&self) -> Result<Option<(i64, usize)>, SheetError> {
        Ok(Some((7, self.o.lock().unwrap().len())))
    }
    async fn gui(&self, lenh: Vec<Value>) -> Result<(), SheetError> {
        lenh.iter().for_each(|l| self.lam(l));
        self.lenh.lock().unwrap().extend(lenh);
        if std::mem::take(&mut *self.mat_tra_loi.lock().unwrap()) {
            return Err(SheetError::Network);
        }
        Ok(())
    }
}

async fn nguon(pool: &PgPool, kind: &str) -> SheetSourceRow {
    let id: Uuid = sqlx::query_scalar(
        "INSERT INTO sheet_sources (kind, label, sheet_id, sheet_range, header_row) VALUES ($1, $1 || ' thử', 'id-gia-khong-co-that-' || replace($1, '_', '-'), 'A:Z', 1) RETURNING id",
    )
    .bind(kind)
    .fetch_one(pool)
    .await
    .unwrap();
    sheet_sources::get(pool, id).await.unwrap().unwrap()
}

fn tb(code: &str, vi_tri: &str, tan_suat: &str) -> EquipmentInput {
    EquipmentInput {
        code: code.into(),
        name: "Loa thử".into(),
        group: "ÂM THANH".into(),
        type_label: "LOA".into(),
        location: vi_tri.into(),
        model_code: String::new(),
        frequency_label: tan_suat.into(),
    }
}

async fn phien(pool: &PgPool, code: &str) -> (Uuid, i64) {
    sqlx::query_as("SELECT id, (extract(epoch from updated_at) * 1000000)::bigint FROM equipment WHERE code = $1").bind(code).fetch_one(pool).await.unwrap()
}

async fn vi_tri(pool: &PgPool, code: &str) -> (String, String) {
    sqlx::query_as("SELECT COALESCE(location, ''), frequency_label FROM equipment WHERE code = $1").bind(code).fetch_one(pool).await.unwrap()
}

async fn trang_thai(pool: &PgPool) -> Vec<(String, String)> {
    sqlx::query_as("SELECT viec || ' ' || ma || ' ' || CASE WHEN viec = 'SUA' THEN khoa ELSE '' END, trang_thai FROM sheet_cho_ghi ORDER BY 1, luc").fetch_all(pool).await.unwrap()
}

async fn chon(pool: &PgPool) -> Vec<hang_cho::Viec> {
    let ids: Vec<Uuid> = sqlx::query_scalar("SELECT id FROM sheet_cho_ghi WHERE trang_thai IN ('CHO_DUYET', 'XUNG_DOT')").fetch_all(pool).await.unwrap();
    hang_cho::theo_id(pool, &ids).await.unwrap()
}

#[tokio::test]
async fn ghi_nguoc_len_sheet() {
    let Ok(url) = std::env::var("TEST_DATABASE_URL") else {
        eprintln!("Bỏ qua: chưa đặt TEST_DATABASE_URL");
        return;
    };
    let pool = PgPoolOptions::new().max_connections(4).connect(&url).await.expect("kết nối database thử");
    sqlx::raw_sql("DROP SCHEMA public CASCADE; CREATE SCHEMA public;").execute(&pool).await.unwrap();
    maintenance_dashboard::server::db::run_migrations(&pool).await.expect("chạy migration");
    let ad: Uuid = sqlx::query_scalar("INSERT INTO users (username, full_name, password_hash, role) VALUES ('quan_tri', 'Quản trị thử', 'x', 'ADMIN') RETURNING id")
        .fetch_one(&pool)
        .await
        .unwrap();

    // ================= Danh sách thiết bị =================
    let sheet = Gia::moi(&[
        &["ID THIẾT BỊ", "NHÓM THIẾT BỊ", "LOẠI", "GHI RIÊNG", "TÊN THIẾT BỊ", "VỊ TRÍ", "MODEL", "TẦN SUẤT BẢO TRÌ"],
        &["A0001", "ÂM THANH", "LOA", "riêng 1", "Loa thử", "Sảnh A", "", "6 tháng"],
        &["A0002", "ÂM THANH", "LOA", "riêng 2", "Loa thử", "Sảnh A", "", ""],
        &[],
        &["", "", "", "dòng ghi chú cuối", "", "", "", ""],
    ]);
    let dong_bo = |src: SheetSourceRow, rows: Vec<Vec<String>>| {
        let pool = pool.clone();
        async move { sync::run_rows(&pool, ad, &src, &rows, true).await.unwrap() }
    };

    // Chưa khai nguồn nào: thêm trong app không tạo hàng chờ
    sqlx::query("INSERT INTO equipment_groups (name) VALUES ('ÂM THANH')").execute(&pool).await.unwrap();
    sqlx::query("INSERT INTO equipment (code, name, group_id, type_label, frequency_label) SELECT 'M1', 'Mẫu', id, 'LOA', 'Chưa đặt' FROM equipment_groups").execute(&pool).await.unwrap();
    equipment::create(&pool, ad, &tb("A0000", "", "1 năm")).await.unwrap();
    assert!(trang_thai(&pool).await.is_empty());

    let src = nguon(&pool, "equipment").await;
    dong_bo(src.clone(), sheet.bang()).await;

    // Thêm mới: tự ghi một dòng ngay dưới dòng dữ liệu cuối, không đụng cột riêng và dòng ghi chú
    equipment::create(&pool, ad, &tb("a0003", "Sảnh B", "3 tháng")).await.unwrap();
    ghi::tu_chay(&pool, &src, &sheet).await.unwrap();
    let b = sheet.bang();
    assert_eq!(b[3], ["A0003", "ÂM THANH", "LOA", "", "Loa thử", "Sảnh B", "", "3 tháng"]);
    assert_eq!(b[5][3], "dòng ghi chú cuối", "chèn dòng, không ghi đè: {b:?}");
    assert_eq!(b[0].len(), 8, "không thêm cột");
    assert_eq!(trang_thai(&pool).await, [("THEM A0003 ".to_string(), "DA_GHI".to_string())]);
    // Chạy lại không thêm lần nữa
    ghi::tu_chay(&pool, &src, &sheet).await.unwrap();
    assert_eq!(sheet.bang().len(), 6);

    // Mất câu trả lời của Google sau khi đã ghi: dòng vẫn chờ, lượt sau nhận ra đã có, không thêm trùng
    equipment::create(&pool, ad, &tb("A0004", "", "1 năm")).await.unwrap();
    *sheet.mat_tra_loi.lock().unwrap() = true;
    ghi::tu_chay(&pool, &src, &sheet).await.unwrap();
    let d = duyet::danh_sach(&pool).await.unwrap();
    assert_eq!((d.cho_ghi.len(), d.cho_ghi[0].so), (1, 1));
    assert!(d.cho_ghi[0].loi.contains("Không kết nối được Google"), "{}", d.cho_ghi[0].loi);
    ghi::tu_chay(&pool, &src, &sheet).await.unwrap();
    assert_eq!(sheet.bang().iter().filter(|r| r.first().is_some_and(|c| c == "A0004")).count(), 1);
    assert!(duyet::danh_sach(&pool).await.unwrap().cho_ghi.is_empty());

    // Sửa: chờ duyệt, chưa ghi gì lên Sheet
    let truoc = sheet.so_lenh();
    let (id, v) = phien(&pool, "A0001").await;
    equipment::update(&pool, ad, id, v, &tb("", "Sảnh C", "3 tháng")).await.unwrap();
    ghi::tu_chay(&pool, &src, &sheet).await.unwrap();
    assert_eq!(sheet.so_lenh(), truoc, "chưa duyệt thì không ghi");
    // Sửa tiếp: vẫn một dòng cho mỗi trường, giá trị cũ là của Sheet
    let (id, v) = phien(&pool, "A0001").await;
    equipment::update(&pool, ad, id, v, &tb("", "Sảnh D", "3 tháng")).await.unwrap();
    let d = duyet::danh_sach(&pool).await.unwrap();
    let mut x: Vec<_> = d.items.iter().map(|i| (i.loai, i.truong.as_str(), i.cu.as_str(), i.moi.as_str(), i.xung_dot)).collect();
    x.sort_by_key(|i| i.1);
    assert_eq!(x, [(LoaiViec::Sua, "Tần suất", "6 tháng", "3 tháng", false), (LoaiViec::Sua, "Vị trí", "Sảnh A", "Sảnh D", false)]);
    assert_eq!(d.items[0].nguon, "equipment thử");

    // Đồng bộ trong lúc chờ: app lấy nội dung của Sheet; duyệt xong thì cả hai bên là nội dung mới, chỉ hai ô đổi
    dong_bo(src.clone(), sheet.bang()).await;
    assert_eq!(vi_tri(&pool, "A0001").await.0, "Sảnh A");
    let k = ghi::duyet(&pool, &src, &sheet, chon(&pool).await, ad).await.unwrap();
    assert_eq!((k.da_ghi, k.xung_dot, k.loi.len()), (2, 0, 0));
    assert_eq!(sheet.so_lenh(), truoc + 2);
    assert_eq!(sheet.bang()[1], ["A0001", "ÂM THANH", "LOA", "riêng 1", "Loa thử", "Sảnh D", "", "3 tháng"]);
    assert_eq!(vi_tri(&pool, "A0001").await, ("Sảnh D".to_string(), "3 tháng".to_string()));

    // Sửa rồi sửa về như cũ: không còn gì chờ duyệt
    for vt in ["Sảnh E", "Sảnh D"] {
        let (id, v) = phien(&pool, "A0001").await;
        equipment::update(&pool, ad, id, v, &tb("", vt, "3 tháng")).await.unwrap();
    }
    assert!(chon(&pool).await.is_empty());

    // Xung đột: Sheet cũng bị sửa. Giữ bản app / Giữ bản Sheet
    let (id, v) = phien(&pool, "A0001").await;
    equipment::update(&pool, ad, id, v, &tb("", "App 1", "1 năm")).await.unwrap();
    sheet.dat(1, 5, "Sheet 1");
    sheet.dat(1, 7, "2 tháng");
    ghi::tu_chay(&pool, &src, &sheet).await.unwrap();
    let d = duyet::danh_sach(&pool).await.unwrap();
    assert!(d.items.len() == 2 && d.items.iter().all(|i| i.xung_dot), "{:?}", d.items);
    let ds = chon(&pool).await;
    let (vt, ts): (Vec<_>, Vec<_>) = ds.into_iter().partition(|v| v.khoa == "location");
    // Sheet lại đổi tiếp sau khi Admin nhìn: hỏi lại, không ghi đè
    sheet.dat(1, 5, "Sheet 2");
    let k = ghi::duyet(&pool, &src, &sheet, vt, ad).await.unwrap();
    assert_eq!((k.da_ghi, k.xung_dot), (0, 1));
    let vt = chon(&pool).await.into_iter().filter(|v| v.khoa == "location").collect::<Vec<_>>();
    assert_eq!(vt[0].tren_sheet, "Sheet 2");
    assert_eq!(ghi::duyet(&pool, &src, &sheet, vt, ad).await.unwrap().da_ghi, 1);
    assert_eq!(sheet.bang()[1][5], "App 1");
    ghi::bo(&pool, &ts[0], ad).await.unwrap(); // `ts` lấy lúc đang xung đột
    assert_eq!(vi_tri(&pool, "A0001").await, ("App 1".to_string(), "2 tháng".to_string()), "giữ bản Sheet: app theo Sheet");
    assert_eq!(sheet.bang()[1][7], "2 tháng");

    // Bỏ thay đổi: app quay về giá trị cũ
    let (id, v) = phien(&pool, "A0001").await;
    equipment::update(&pool, ad, id, v, &tb("", "App 1", "1 năm")).await.unwrap();
    ghi::bo(&pool, &chon(&pool).await[0], ad).await.unwrap();
    assert_eq!(vi_tri(&pool, "A0001").await.1, "2 tháng");

    // Ô công thức và ID trùng trên Sheet: không ghi, nói rõ lý do
    let (id, v) = phien(&pool, "A0002").await;
    equipment::update(&pool, ad, id, v, &tb("", "Sảnh F", "Chưa đặt")).await.unwrap();
    sheet.dat(2, 5, "=X1");
    sqlx::query("UPDATE sheet_cho_ghi SET cu = 'CT' WHERE trang_thai = 'CHO_DUYET'").execute(&pool).await.unwrap();
    let k = ghi::duyet(&pool, &src, &sheet, chon(&pool).await, ad).await.unwrap();
    assert!(k.da_ghi == 0 && k.loi[0].contains("công thức"), "{:?}", k);
    sheet.dat(1, 0, "A0002");
    let k = ghi::duyet(&pool, &src, &sheet, chon(&pool).await, ad).await.unwrap();
    assert!(k.da_ghi == 0 && k.loi[0].contains("trùng ID"), "{:?}", k);
    // 3a: Sheet có hai dòng trùng ID thì không nhận dòng nào, thiết bị trong app giữ nguyên
    let p = dong_bo(src.clone(), sheet.bang()).await;
    assert!(!p.not_in_sheet.contains(&"A0002".to_string()), "{:?}", p.not_in_sheet);
    assert_eq!(vi_tri(&pool, "A0002").await.0, "Sảnh F");
    sqlx::query("DELETE FROM sheet_cho_ghi").execute(&pool).await.unwrap();

    // ================= Lịch sử bảo trì =================
    let ls = nguon(&pool, "maintenance_log").await;
    let today = auto_plan::today(&pool).await.unwrap();
    let ngay = |b: i64| (today - Duration::days(b)).format("%d/%m/%Y").to_string();
    let (n9, n5) = (ngay(9), ngay(5));
    let so = Gia::moi(&[
        &["NGÀY BẢO TRÌ", "ID THIẾT BỊ", "TÊN THIẾT BỊ", "HÌNH THỨC", "NỘI DUNG BẢO TRÌ", "NGƯỜI THỰC HIỆN", "NGƯỜI HỖ TRỢ", "GHI CHÚ"],
        &[&n9, "A0001", "=VLOOKUP(B2,X:Y,2,0)", "Định kỳ", "Vệ sinh", "An", "", ""],
        &[&n9, "A0001", "=VLOOKUP(B3,X:Y,2,0)", "Định kỳ", "Vệ sinh", "Bình", "", ""],
        &[&n9, "A0001", "=VLOOKUP(B4,X:Y,2,0)", "Định kỳ", "Vệ sinh", "Chi", "", ""],
    ]);
    dong_bo(ls.clone(), so.bang()).await;
    let lan = |content: &str, back: i64| NewEntry {
        code: "A0003".into(),
        date: ngay(back),
        form: "Đột xuất".into(),
        content: content.into(),
        performed_by: "An".into(),
        helper: String::new(),
        note: String::new(),
    };
    let con = |pool: PgPool| async move {
        sqlx::query_as::<_, (String, String)>("SELECT COALESCE(performed_by, ''), split_part(fingerprint, '#', 2) FROM maintenance_log_entries WHERE equipment_code = 'A0001' ORDER BY 2")
            .fetch_all(&pool)
            .await
            .unwrap()
    };

    // Thêm lần bảo trì: ghi một dòng cuối, cột công thức thì chép công thức; đồng bộ lại không nhân đôi
    history::add_entry(&pool, ad, lan("Thay cầu chì", 5), today).await.unwrap();
    ghi::tu_chay(&pool, &ls, &so).await.unwrap();
    let b = so.o.lock().unwrap().clone();
    assert_eq!(b[4], [n5.as_str(), "A0003", "=VLOOKUP(B4,X:Y,2,0)", "Đột xuất", "Thay cầu chì", "An"]);
    let p = dong_bo(ls.clone(), so.bang()).await;
    assert_eq!((p.new_rows, p.unchanged_rows), (0, 4));

    // Thêm rồi xóa ngay khi chưa ghi: không có gì để ghi hay duyệt
    history::add_entry(&pool, ad, lan("Nhập nhầm", 4), today).await.unwrap();
    let id: Uuid = sqlx::query_scalar("SELECT id FROM maintenance_log_entries WHERE content = 'Nhập nhầm'").fetch_one(&pool).await.unwrap();
    assert!(!history::delete_entry(&pool, ad, &id.to_string()).await.unwrap().contains("chờ Admin"));
    ghi::tu_chay(&pool, &ls, &so).await.unwrap();
    assert_eq!(so.bang().len(), 5);

    // Xóa dòng giữa trong ba dòng giống hệt: duyệt thì đúng dòng đó mất ở cả hai bên, đồng bộ lại không hiện ra dòng thừa
    let id: Uuid = sqlx::query_scalar("SELECT id FROM maintenance_log_entries WHERE performed_by = 'Bình'").fetch_one(&pool).await.unwrap();
    assert!(history::delete_entry(&pool, ad, &id.to_string()).await.unwrap().contains("chờ Admin duyệt"));
    let d = duyet::danh_sach(&pool).await.unwrap();
    assert_eq!((d.items.len(), d.items[0].loai, d.items[0].cu.as_str()), (1, LoaiViec::Xoa, format!("{n9} (Vệ sinh)").as_str()));
    dong_bo(ls.clone(), so.bang()).await;
    assert_eq!(con(pool.clone()).await.len(), 3, "trong lúc chờ, đồng bộ lấy lại nội dung Sheet");
    *so.mat_tra_loi.lock().unwrap() = true;
    assert!(ghi::duyet(&pool, &ls, &so, chon(&pool).await, ad).await.is_err(), "mất câu trả lời sau khi Sheet đã xóa");
    assert_eq!(so.bang().len(), 4);
    let k = ghi::duyet(&pool, &ls, &so, chon(&pool).await, ad).await.unwrap();
    assert_eq!((k.da_ghi, so.bang().len()), (1, 4), "làm lại không xóa thêm dòng nào");
    let hai = [("An".to_string(), "1".to_string()), ("Chi".to_string(), "2".to_string())];
    assert_eq!(con(pool.clone()).await, hai);
    let p = dong_bo(ls.clone(), so.bang()).await;
    assert_eq!(p.new_rows, 0);
    assert_eq!(con(pool.clone()).await, hai);

    // Bỏ thay đổi: lần bảo trì hiện lại trong app, Sheet để nguyên
    let id: Uuid = sqlx::query_scalar("SELECT id FROM maintenance_log_entries WHERE performed_by = 'Chi'").fetch_one(&pool).await.unwrap();
    history::delete_entry(&pool, ad, &id.to_string()).await.unwrap();
    assert_eq!(con(pool.clone()).await.len(), 1);
    ghi::bo(&pool, &chon(&pool).await[0], ad).await.unwrap();
    assert_eq!(con(pool.clone()).await, hai);

    // Sheet đã sửa người thực hiện sau khi app đọc: xung đột, giữ bản app thì mới xóa
    history::delete_entry(&pool, ad, &id.to_string()).await.unwrap();
    so.dat(2, 5, "Dũng");
    let k = ghi::duyet(&pool, &ls, &so, chon(&pool).await, ad).await.unwrap();
    assert_eq!((k.da_ghi, k.xung_dot, so.bang().len()), (0, 1, 4));
    let k = ghi::duyet(&pool, &ls, &so, chon(&pool).await, ad).await.unwrap();
    assert_eq!((k.da_ghi, so.bang().len()), (1, 3));
    assert_eq!(con(pool.clone()).await, hai[..1]);
    assert!(so.lenh.lock().unwrap().iter().all(|l| l.get("insertDimension").is_none_or(|x| x["range"]["dimension"] == "ROWS")), "không bao giờ thêm cột");
}

/// Sửa lần bảo trì: chưa lên Sheet thì sửa thẳng dòng đang chờ ghi; đã lên thì Admin duyệt mới đổi ô, chỉ những ô khác.
#[tokio::test]
async fn sua_lan_bao_tri_roi_ghi_len_sheet() {
    use maintenance_dashboard::server::auth::users::{AuthUser, Role};
    let Ok(url) = std::env::var("TEST_DATABASE_URL") else {
        eprintln!("Bỏ qua: chưa đặt TEST_DATABASE_URL");
        return;
    };
    let pool = PgPoolOptions::new().max_connections(4).connect(&url).await.expect("kết nối database thử");
    sqlx::raw_sql("DROP SCHEMA public CASCADE; CREATE SCHEMA public;").execute(&pool).await.unwrap();
    maintenance_dashboard::server::db::run_migrations(&pool).await.expect("chạy migration");
    let ad: Uuid = sqlx::query_scalar("INSERT INTO users (username, full_name, password_hash, role) VALUES ('quan_tri', 'Quản trị thử', 'x', 'ADMIN') RETURNING id").fetch_one(&pool).await.unwrap();
    let me = AuthUser { id: ad, username: "quan_tri".into(), full_name: "Quản trị thử".into(), role: Role::Admin, must_change_password: false, department_id: None, xem_thu: false };
    sqlx::query("INSERT INTO equipment_groups (name) VALUES ('ÂM THANH')").execute(&pool).await.unwrap();
    sqlx::query("INSERT INTO equipment (code, name, group_id, type_label, frequency_label) SELECT 'M1', 'Mẫu', id, 'LOA', 'Chưa đặt' FROM equipment_groups").execute(&pool).await.unwrap();
    for ma in ["A1", "A2"] {
        equipment::create(&pool, ad, &EquipmentInput { code: ma.into(), ..tb("", "Sảnh A", "6 tháng") }).await.unwrap();
    }
    let ls = nguon(&pool, "maintenance_log").await;
    let today = auto_plan::today(&pool).await.unwrap();
    let ngay = |b: i64| (today - Duration::days(b)).format("%d/%m/%Y").to_string();
    let so = Gia::moi(&[
        &["NGÀY BẢO TRÌ", "ID THIẾT BỊ", "TÊN THIẾT BỊ", "HÌNH THỨC", "NỘI DUNG BẢO TRÌ", "NGƯỜI THỰC HIỆN", "NGƯỜI HỖ TRỢ", "GHI CHÚ"],
        &[&ngay(9), "A1", "=VLOOKUP(B2,X:Y,2,0)", "Định kỳ", "Vệ sinh", "An", "", ""],
        &[&ngay(9), "A1", "=VLOOKUP(B3,X:Y,2,0)", "Định kỳ", "Vệ sinh", "Bình", "", ""],
        &[&ngay(8), "A2", "=VLOOKUP(B4,X:Y,2,0)", "Định kỳ", "Vệ sinh", "Chi", "", ""],
    ]);
    let dong_bo = |rows: Vec<Vec<String>>| {
        let (pool, ls) = (pool.clone(), ls.clone());
        async move { sync::run_rows(&pool, ad, &ls, &rows, true).await.unwrap() }
    };
    dong_bo(so.bang()).await;
    let lan = |ma: &str, b: i64, nd: &str, ai: &str| NewEntry { code: ma.into(), date: ngay(b), form: "Định kỳ".into(), content: nd.into(), performed_by: ai.into(), helper: String::new(), note: String::new() };
    let id = |ai: &'static str| {
        let pool = pool.clone();
        async move { sqlx::query_scalar::<_, Uuid>("SELECT id FROM maintenance_log_entries WHERE performed_by = $1").bind(ai).fetch_one(&pool).await.unwrap().to_string() }
    };
    let app = || async {
        sqlx::query_as::<_, (String, String, String)>("SELECT equipment_code, content, performed_by FROM maintenance_log_entries ORDER BY performed_by").fetch_all(&pool).await.unwrap()
            .into_iter().map(|r| format!("{} {} {}", r.0, r.1, r.2)).collect::<Vec<_>>()
    };

    // Chưa lên Sheet: sửa cả thiết bị, nội dung rồi mới ghi, Sheet chỉ có bản cuối
    history::add_entry(&pool, ad, lan("A1", 2, "Gõ sai", "Dũng"), today).await.unwrap();
    let m = history::update_entry(&pool, &me, &id("Dũng").await, lan("A2", 1, "Thay lọc", "Dũng"), today).await.unwrap();
    assert!(!m.contains("chờ Admin"), "{m}");
    ghi::tu_chay(&pool, &ls, &so).await.unwrap();
    assert_eq!(so.o.lock().unwrap()[4], [ngay(1).as_str(), "A2", "=VLOOKUP(B4,X:Y,2,0)", "Định kỳ", "Thay lọc", "Dũng"]);
    let p = dong_bo(so.bang()).await;
    assert_eq!((p.new_rows, p.unchanged_rows), (0, 4));

    // Đã lên Sheet: app đổi ngay, Sheet chờ duyệt; duyệt thì đúng dòng đó đổi, công thức còn nguyên
    let m = history::update_entry(&pool, &me, &id("Bình").await, lan("A2", 7, "Siết ốc", "Bình"), today).await.unwrap();
    assert!(m.contains("chờ Admin"), "{m}");
    assert_eq!(app().await, ["A1 Vệ sinh An", "A2 Siết ốc Bình", "A2 Vệ sinh Chi", "A2 Thay lọc Dũng"]);
    ghi::tu_chay(&pool, &ls, &so).await.unwrap();
    assert_eq!(so.bang()[2][4], "Vệ sinh", "chưa duyệt thì Sheet để nguyên");
    let k = ghi::duyet(&pool, &ls, &so, chon(&pool).await, ad).await.unwrap();
    assert_eq!((k.da_ghi, k.xung_dot), (1, 0), "{k:?}");
    assert_eq!(so.o.lock().unwrap()[2][..6], [ngay(7).as_str(), "A2", "=VLOOKUP(B3,X:Y,2,0)", "Định kỳ", "Siết ốc", "Bình"]);
    assert_eq!(so.bang()[1][5], "An", "dòng giống hệt bên trên không bị đụng");
    let p = dong_bo(so.bang()).await;
    assert_eq!((p.new_rows, p.unchanged_rows), (0, 4), "đồng bộ lại không nhân đôi");
    assert_eq!(app().await.len(), 4);

    // Bỏ thay đổi: app về như cũ
    history::update_entry(&pool, &me, &id("Chi").await, lan("A1", 8, "Khác hẳn", "Chi"), today).await.unwrap();
    ghi::bo(&pool, &chon(&pool).await[0], ad).await.unwrap();
    assert!(app().await.contains(&"A2 Vệ sinh Chi".to_string()), "{:?}", app().await);
    assert_eq!(dong_bo(so.bang()).await.new_rows, 0);

    // Sửa hai lần liền rồi xóa: chỉ còn một việc xóa, duyệt thì đúng dòng mất
    history::update_entry(&pool, &me, &id("Chi").await, lan("A2", 8, "Lần một", "Chi"), today).await.unwrap();
    history::update_entry(&pool, &me, &id("Chi").await, lan("A2", 8, "Lần hai", "Chi"), today).await.unwrap();
    assert_eq!(chon(&pool).await.len(), 1);
    history::delete_entry(&pool, ad, &id("Chi").await).await.unwrap();
    let k = ghi::duyet(&pool, &ls, &so, chon(&pool).await, ad).await.unwrap();
    assert_eq!(k.da_ghi, 1, "{k:?}");
    assert_eq!(so.bang().iter().skip(1).map(|r| r[5].clone()).collect::<Vec<_>>(), ["An", "Bình", "Dũng"]);
    assert_eq!(dong_bo(so.bang()).await.new_rows, 0);
}

/// Đổi ID thiết bị (chốt 24/12/2026): Sheet còn ID cũ vẫn về đúng thiết bị, không nhân đôi dòng; Admin duyệt thì ô ID đổi.
#[tokio::test]
async fn doi_id_roi_ghi_len_sheet() {
    use maintenance_dashboard::server::auth::users::{AuthUser, Role};
    use maintenance_dashboard::server::doi_ma::{chay, soan};
    let Ok(url) = std::env::var("TEST_DATABASE_URL") else {
        eprintln!("Bỏ qua: chưa đặt TEST_DATABASE_URL");
        return;
    };
    let pool = PgPoolOptions::new().max_connections(4).connect(&url).await.expect("kết nối database thử");
    sqlx::raw_sql("DROP SCHEMA public CASCADE; CREATE SCHEMA public;").execute(&pool).await.unwrap();
    maintenance_dashboard::server::db::run_migrations(&pool).await.expect("chạy migration");
    let ad: Uuid = sqlx::query_scalar("INSERT INTO users (username, full_name, password_hash, role) VALUES ('quan_tri', 'Quản trị thử', 'x', 'ADMIN') RETURNING id").fetch_one(&pool).await.unwrap();
    let me = AuthUser { id: ad, username: "quan_tri".into(), full_name: "Quản trị thử".into(), role: Role::Admin, must_change_password: false, department_id: None, xem_thu: false };
    let (ds, ls) = (nguon(&pool, "equipment").await, nguon(&pool, "maintenance_log").await);
    let sheet = Gia::moi(&[
        &["ID THIẾT BỊ", "NHÓM THIẾT BỊ", "LOẠI", "GHI RIÊNG", "TÊN THIẾT BỊ", "VỊ TRÍ", "MODEL", "TẦN SUẤT BẢO TRÌ"],
        &["A1", "ÂM THANH", "LOA", "riêng 1", "Loa cũ", "Sảnh A", "", "6 tháng"],
        &["A2", "ÂM THANH", "LOA", "riêng 2", "Loa hai", "Sảnh A", "", ""],
    ]);
    let ngay = (auto_plan::today(&pool).await.unwrap() - Duration::days(9)).format("%d/%m/%Y").to_string();
    let so = Gia::moi(&[
        &["NGÀY BẢO TRÌ", "ID THIẾT BỊ", "TÊN THIẾT BỊ", "HÌNH THỨC", "NỘI DUNG BẢO TRÌ", "NGƯỜI THỰC HIỆN", "NGƯỜI HỖ TRỢ", "GHI CHÚ"],
        &[&ngay, "A1", "Loa", "Định kỳ", "Vệ sinh", "An", "", ""],
        &[&ngay, "a1", "Loa", "Định kỳ", "Vệ sinh", "An", "", ""],
        &[&ngay, "A2", "Loa", "Định kỳ", "Vệ sinh", "An", "", ""],
    ]);
    let dong_bo = |src: &SheetSourceRow, rows: Vec<Vec<String>>| {
        let (pool, src) = (pool.clone(), src.clone());
        async move { sync::run_rows(&pool, ad, &src, &rows, true).await.unwrap() }
    };
    dong_bo(&ds, sheet.bang()).await;
    dong_bo(&ls, so.bang()).await;
    let dem = || async { sqlx::query_as::<_, (String, i64)>("SELECT upper(equipment_code), count(*) FROM maintenance_log_entries GROUP BY 1 ORDER BY 1").fetch_all(&pool).await.unwrap() };
    let co = |v: &[(&str, i64)]| v.iter().map(|x| (x.0.to_string(), x.1)).collect::<Vec<_>>();
    assert_eq!(dem().await, co(&[("A1", 2), ("A2", 1)]));

    let (id, _) = phien(&pool, "A1").await;
    soan::sua(&pool, ad, &id.to_string(), "kt-at-loa-00001", "Loa mới").await.unwrap();
    let x = chay::xem(&pool, ad).await.unwrap();
    assert_eq!((x.so_ma, x.so_ten, x.bao_tri, x.sheet.len(), x.chan.as_str()), (1, 1, 2, 2, ""));
    let k = chay::chay(&pool, &me, &x.dau).await.unwrap();
    assert!(k.ok, "{}", k.message);
    let moi = "KT-AT-LOA-00001";
    assert_eq!(dem().await, co(&[("A2", 1), (moi, 2)]));

    // Sheet chưa đổi gì: đồng bộ không sinh thiết bị A1, không kéo tên cũ về, không nhân đôi lịch sử
    let p = dong_bo(&ds, sheet.bang()).await;
    assert_eq!((p.new_rows, p.not_in_sheet.len()), (0, 0));
    let tb: Vec<(String, String)> = sqlx::query_as("SELECT code, name FROM equipment ORDER BY code").fetch_all(&pool).await.unwrap();
    assert_eq!(tb, [("A2".to_string(), "Loa hai".to_string()), (moi.to_string(), "Loa mới".to_string())]);
    let p = dong_bo(&ls, so.bang()).await;
    assert_eq!((p.new_rows, p.unchanged_rows), (0, 3));
    assert_eq!(dem().await, co(&[("A2", 1), (moi, 2)]));

    // Đổi ID là đã duyệt (2a, 28/12/2026): không hiện lại ở Chờ duyệt, app tự ghi đúng các ô ID và ô tên
    let da: i64 = sqlx::query_scalar("SELECT count(*) FROM sheet_cho_ghi WHERE trang_thai = 'CHO_DUYET' AND da_duyet_boi = $1").bind(ad).fetch_one(&pool).await.unwrap();
    assert_eq!(da, 4);
    ghi::tu_chay(&pool, &ds, &sheet).await.unwrap();
    assert_eq!((sheet.so_lenh(), so.so_lenh()), (0, 0));
    let (cua_ds, cua_ls): (Vec<_>, Vec<_>) = chon(&pool).await.into_iter().partition(|v| v.kind == "equipment");
    assert_eq!((cua_ds.len(), cua_ls.len()), (2, 2));
    let k = ghi::duyet(&pool, &ds, &sheet, cua_ds, ad).await.unwrap();
    assert_eq!((k.da_ghi, k.xung_dot, k.loi.len()), (2, 0, 0), "{k:?}");
    assert_eq!(sheet.bang()[1], [moi, "ÂM THANH", "LOA", "riêng 1", "Loa mới", "Sảnh A", "", "6 tháng"]);
    assert_eq!(sheet.bang()[2][0], "A2");
    let k = ghi::duyet(&pool, &ls, &so, cua_ls, ad).await.unwrap();
    assert_eq!((k.da_ghi, k.loi.len()), (2, 0), "{k:?}");
    assert_eq!(so.bang().iter().map(|r| r[2].clone()).collect::<Vec<_>>(), ["TÊN THIẾT BỊ", "Loa mới", "Loa mới", "Loa"], "cột tên đổi theo, thiết bị khác giữ nguyên");
    assert_eq!(so.bang().iter().map(|r| r[1].clone()).collect::<Vec<_>>(), ["ID THIẾT BỊ", moi, moi, "A2"]);
    let p = dong_bo(&ds, sheet.bang()).await;
    assert_eq!((p.new_rows, p.updated_rows), (0, 0));
    let p = dong_bo(&ls, so.bang()).await;
    assert_eq!((p.new_rows, p.unchanged_rows), (0, 3), "Sheet ghi ID mới vẫn là đúng các dòng cũ");

    // Sửa tên ở form Sửa thiết bị: cột tên ở Lịch sử bảo trì cũng chờ duyệt; sửa về như cũ thì thôi
    let ten = |t: &str| EquipmentInput { name: t.into(), ..self::tb("", "Sảnh A", "6 tháng") };
    let cho_ten = || async { chon(&pool).await.into_iter().filter(|v| v.kind == "maintenance_log").map(|v| (v.cu, v.moi)).collect::<Vec<_>>() };
    let (id, v) = phien(&pool, moi).await;
    equipment::update(&pool, ad, id, v, &ten("Loa khác")).await.unwrap();
    assert_eq!(cho_ten().await, [("Loa mới".to_string(), "Loa khác".to_string())]);
    let (id, v) = phien(&pool, moi).await;
    equipment::update(&pool, ad, id, v, &ten("Loa mới")).await.unwrap();
    assert!(cho_ten().await.is_empty());

    // Người khác gõ thêm dòng bằng ID cũ: về đúng thiết bị
    so.o.lock().unwrap().push([ngay.as_str(), "A1", "", "Đột xuất", "Thay loa", "Bình"].map(String::from).to_vec());
    assert_eq!(dong_bo(&ls, so.bang()).await.new_rows, 1);
    assert_eq!(dem().await, co(&[("A2", 1), (moi, 3)]));
}

/// Đổi ID, tên ở Lịch sử sửa chữa: duyệt thì Sheet đổi theo app, bỏ thì app quay về như Sheet, không lần nào lặp dòng.
#[tokio::test]
async fn ten_khac_o_lich_su_sua_chua_ghi_len_sheet() {
    use maintenance_dashboard::server::auth::users::{AuthUser, Role};
    use maintenance_dashboard::server::databases::group_migrations;
    use maintenance_dashboard::server::doi_ma::khac_ten;
    let Ok(url) = std::env::var("TEST_DATABASE_URL") else {
        eprintln!("Bỏ qua: chưa đặt TEST_DATABASE_URL");
        return;
    };
    let pool = PgPoolOptions::new().max_connections(4).connect(&url).await.expect("kết nối database thử");
    sqlx::raw_sql("DROP SCHEMA public CASCADE; CREATE SCHEMA public;").execute(&pool).await.unwrap();
    maintenance_dashboard::server::db::run_migrations(&pool).await.expect("chạy migration");
    assert_eq!(group_migrations::run_all(&pool).await, 0, "cập nhật cấu trúc theo nhóm");
    let ad: Uuid = sqlx::query_scalar("INSERT INTO users (username, full_name, password_hash, role) VALUES ('quan_tri', 'Quản trị thử', 'x', 'ADMIN') RETURNING id").fetch_one(&pool).await.unwrap();
    let me = AuthUser { id: ad, username: "quan_tri".into(), full_name: "Quản trị thử".into(), role: Role::Admin, must_change_password: false, department_id: None, xem_thu: false };
    sqlx::raw_sql(
        "INSERT INTO equipment_groups (name) VALUES ('Điện');
         INSERT INTO equipment (code, name, group_id, type_label, frequency_label) SELECT m, t, id, 'X', 'Chưa đặt' FROM equipment_groups, (VALUES ('A1', 'Bơm số 1'), ('A2', 'Quạt')) v(m, t);",
    )
    .execute(&pool)
    .await
    .unwrap();
    let src = nguon(&pool, "repair_log").await;
    let so = Gia::moi(&[
        &["NGÀY GHI NHẬN", "ID THIẾT BỊ", "TÊN THIẾT BỊ", "VỊ TRÍ", "TÌNH TRẠNG / MÃ LỖI"],
        &["01/12/2026", "A1", "Bơm cũ", "dòng 1", "Hỏng"],
        // Đổi tên dòng 1 xong thì hai dòng này giống hệt nhau: dấu của dòng 2 lùi một số
        &["01/12/2026", "A1", "Bơm số 1", "dòng 2", "Hỏng"],
        &["02/12/2026", "X9", "Quạt", "dòng 3", "Kêu"],
        &["03/12/2026", "", "Vỡ kính", "dòng 4", "Vỡ"],
    ]);
    let goc = so.bang();
    let dong_bo = || async { let p = sync::run_rows(&pool, ad, &src, &so.bang(), true).await.unwrap(); (p.new_rows, p.unchanged_rows) };
    let app = || async { sqlx::query_as::<_, (String, String, String)>("SELECT location, COALESCE(equipment_code, ''), title FROM repair_log_entries ORDER BY location").fetch_all(&pool).await.unwrap() };
    let tren = |b: Vec<Vec<String>>| b[1..].iter().map(|r| (r[3].clone(), r[1].clone(), r[2].clone())).collect::<Vec<_>>();
    assert_eq!(dong_bo().await, (4, 0));

    let khoa: Vec<_> = khac_ten::trang(&pool, false, 1).await.unwrap().dong.into_iter().map(|d| d.khoa).collect();
    assert_eq!(khoa.len(), 2);
    let k = khac_ten::doi(&pool, &me, &khoa).await.unwrap();
    assert_eq!(k.message, "Đã đổi 2 chỗ. App đang ghi 2 dòng lên Google Sheet.");
    let moi = app().await;
    let mut mong = goc.clone();
    mong[1][2] = "Bơm số 1".into();
    mong[3][1] = "A2".into();
    assert_eq!(moi, tren(mong.clone()));
    // Admin đã đồng ý ở Tool hỗ trợ: không nằm trong danh sách chờ duyệt (2a, 28/12/2026)
    assert_eq!(hang_cho::da_duyet(&pool, "repair_log", Some(src.id)).await.unwrap()[&ad].len(), 2);
    sqlx::query("UPDATE sheet_cho_ghi SET da_duyet_boi = NULL").execute(&pool).await.unwrap();
    let mut x: Vec<_> = duyet::danh_sach(&pool).await.unwrap().items.into_iter().map(|i| (i.truong, i.cu, i.moi)).collect();
    x.sort();
    let t = |a: &str, b: &str| ("Thiết bị".to_string(), a.to_string(), b.to_string());
    assert_eq!(x, [t("Bơm cũ", "Bơm số 1"), t("X9 · Quạt", "A2 · Quạt")]);

    // Chưa duyệt: Sheet giữ nguyên, đồng bộ không lặp dòng, không đè chữ mới
    ghi::tu_chay(&pool, &src, &so).await.unwrap();
    assert_eq!((so.so_lenh(), dong_bo().await), (0, (0, 4)));
    assert_eq!(app().await, moi);

    // Duyệt mà mất câu trả lời của Google: lượt đồng bộ sau vẫn không lặp, duyệt lại thì nhận ra đã ghi
    *so.mat_tra_loi.lock().unwrap() = true;
    assert!(ghi::duyet(&pool, &src, &so, chon(&pool).await, ad).await.is_err());
    assert_eq!(so.bang(), mong, "chỉ hai ô đổi");
    assert_eq!(dong_bo().await, (0, 4));
    let k = ghi::duyet(&pool, &src, &so, chon(&pool).await, ad).await.unwrap();
    assert_eq!((k.da_ghi, k.xung_dot, k.loi.len(), so.so_lenh()), (2, 0, 0, 2), "{k:?}");
    assert_eq!((dong_bo().await, app().await), ((0, 4), moi.clone()));

    // Trả lại như cũ: cũng phải duyệt. Duyệt dòng 1, bỏ dòng 3: hai bên vẫn giống nhau
    let lan = khac_ten::cac_lan(&pool).await.unwrap().remove(0);
    let k = khac_ten::tra_lai(&pool, &me, &lan.id).await.unwrap();
    assert_eq!(k.message, "Đã trả lại 2 chỗ. App đang ghi 2 dòng lên Google Sheet.");
    assert_eq!(app().await, tren(goc));
    let (duyet_, bo): (Vec<_>, Vec<_>) = chon(&pool).await.into_iter().partition(|v| v.moi == "Bơm cũ");
    assert_eq!((duyet_.len(), bo.len()), (1, 1));
    let k = ghi::duyet(&pool, &src, &so, duyet_, ad).await.unwrap();
    assert_eq!((k.da_ghi, k.loi.len()), (1, 0), "{k:?}");
    ghi::bo(&pool, &bo[0], ad).await.unwrap();
    mong[1][2] = "Bơm cũ".into();
    assert_eq!(so.bang(), mong);
    assert_eq!((app().await, dong_bo().await), (tren(mong), (0, 4)));

    // Đổi rồi trả lại khi chưa duyệt: không còn gì phải ghi
    khac_ten::doi(&pool, &me, &khoa).await.unwrap();
    assert_eq!(chon(&pool).await.len(), 1);
    let lan = khac_ten::cac_lan(&pool).await.unwrap().remove(0);
    khac_ten::tra_lai(&pool, &me, &lan.id).await.unwrap();
    assert!(chon(&pool).await.is_empty());
}

/// L053: không ghi được hàng chờ thì dữ liệu cũng không lưu, dù thêm, sửa hay xóa.
#[tokio::test]
async fn hang_cho_hong_thi_khong_luu_nua_chung() {
    use maintenance_dashboard::server::auth::users::{AuthUser, Role};
    let Ok(url) = std::env::var("TEST_DATABASE_URL") else {
        eprintln!("Bỏ qua: chưa đặt TEST_DATABASE_URL");
        return;
    };
    let pool = PgPoolOptions::new().max_connections(4).connect(&url).await.expect("kết nối database thử");
    sqlx::raw_sql("DROP SCHEMA public CASCADE; CREATE SCHEMA public;").execute(&pool).await.unwrap();
    maintenance_dashboard::server::db::run_migrations(&pool).await.expect("chạy migration");
    let ad: Uuid = sqlx::query_scalar("INSERT INTO users (username, full_name, password_hash, role) VALUES ('quan_tri', 'Quản trị thử', 'x', 'ADMIN') RETURNING id").fetch_one(&pool).await.unwrap();
    let me = AuthUser { id: ad, username: "quan_tri".into(), full_name: "Quản trị thử".into(), role: Role::Admin, must_change_password: false, department_id: None, xem_thu: false };
    sqlx::query("INSERT INTO equipment_groups (name) VALUES ('ÂM THANH')").execute(&pool).await.unwrap();
    sqlx::query("INSERT INTO equipment (code, name, group_id, type_label, frequency_label) SELECT 'M1', 'Mẫu', id, 'LOA', 'Chưa đặt' FROM equipment_groups").execute(&pool).await.unwrap();
    nguon(&pool, "equipment").await;
    nguon(&pool, "maintenance_log").await;
    let today = auto_plan::today(&pool).await.unwrap();
    let lan = |nd: &str| NewEntry { code: "A1".into(), date: today.format("%d/%m/%Y").to_string(), form: "Định kỳ".into(), content: nd.into(), performed_by: "An".into(), helper: String::new(), note: String::new() };
    equipment::create(&pool, ad, &tb("A1", "Sảnh A", "6 tháng")).await.unwrap();
    history::add_entry(&pool, ad, lan("Vệ sinh"), today).await.unwrap();
    // Coi như đã ghi lên Sheet: sửa, xóa phải tạo việc chờ duyệt
    sqlx::query("UPDATE sheet_cho_ghi SET trang_thai = 'DA_GHI', xong_luc = now()").execute(&pool).await.unwrap();
    let id: String = sqlx::query_scalar("SELECT id::text FROM maintenance_log_entries").fetch_one(&pool).await.unwrap();
    let chup = || async {
        let a: Vec<String> = sqlx::query_scalar("SELECT code || COALESCE(location, '') FROM equipment ORDER BY 1").fetch_all(&pool).await.unwrap();
        let b: Vec<Option<String>> = sqlx::query_scalar("SELECT content FROM maintenance_log_entries ORDER BY 1").fetch_all(&pool).await.unwrap();
        let c: i64 = sqlx::query_scalar("SELECT count(*) FROM sheet_cho_ghi").fetch_one(&pool).await.unwrap();
        (a, b, c)
    };
    let truoc = chup().await;
    let (tb_id, ban) = phien(&pool, "A1").await;

    sqlx::raw_sql("CREATE FUNCTION chan() RETURNS trigger LANGUAGE plpgsql AS $$ BEGIN RAISE EXCEPTION 'hong'; END $$; CREATE TRIGGER chan BEFORE INSERT ON sheet_cho_ghi FOR EACH ROW EXECUTE FUNCTION chan();").execute(&pool).await.unwrap();
    assert!(equipment::create(&pool, ad, &tb("A2", "Kho", "6 tháng")).await.is_err());
    assert!(equipment::update(&pool, ad, tb_id, ban, &tb("A1", "Sảnh B", "6 tháng")).await.is_err());
    assert!(history::add_entry(&pool, ad, lan("Thay lọc"), today).await.is_err());
    assert!(history::update_entry(&pool, &me, &id, lan("Siết ốc"), today).await.is_err());
    assert!(history::delete_entry(&pool, ad, &id).await.is_err());
    assert_eq!(chup().await, truoc);

    // Hết hỏng thì làm lại được, mỗi việc có hàng chờ
    sqlx::raw_sql("DROP TRIGGER chan ON sheet_cho_ghi").execute(&pool).await.unwrap();
    equipment::update(&pool, ad, tb_id, ban, &tb("A1", "Sảnh B", "6 tháng")).await.unwrap();
    history::update_entry(&pool, &me, &id, lan("Siết ốc"), today).await.unwrap();
    assert_eq!(chup().await, (vec!["A1Sảnh B".to_string(), "M1".into()], vec![Some("Siết ốc".to_string())], truoc.2 + 2));
}

async fn mo(ten: &str) -> Option<(PgPool, Uuid)> {
    let Ok(url) = std::env::var("TEST_DATABASE_URL") else {
        eprintln!("Bỏ qua {ten}: chưa đặt TEST_DATABASE_URL");
        return None;
    };
    let pool = PgPoolOptions::new().max_connections(4).connect(&url).await.expect("kết nối database thử");
    sqlx::raw_sql("DROP SCHEMA public CASCADE; CREATE SCHEMA public;").execute(&pool).await.unwrap();
    maintenance_dashboard::server::db::run_migrations(&pool).await.expect("chạy migration");
    let ad = sqlx::query_scalar("INSERT INTO users (username, full_name, password_hash, role) VALUES ('quan_tri', 'Quản trị thử', 'x', 'ADMIN') RETURNING id").fetch_one(&pool).await.unwrap();
    Some((pool, ad))
}

const DAU: &[&str] = &["ID THIẾT BỊ", "NHÓM THIẾT BỊ", "LOẠI", "TÊN THIẾT BỊ", "VỊ TRÍ", "MODEL", "TẦN SUẤT BẢO TRÌ"];

/// 3a: hai file cùng loại đang bật. Chưa chọn thì dòng mới chờ, chọn rồi thì vào đúng file đó; sửa thì vào file có dòng đó.
#[tokio::test]
async fn hai_file_cung_loai() {
    let Some((pool, ad)) = mo("hai_file_cung_loai").await else { return };
    let a = nguon(&pool, "equipment").await;
    sqlx::query("UPDATE sheet_sources SET label = 'File A', sheet_id = 'id-gia-khong-co-that-file-a'").execute(&pool).await.unwrap();
    let b = nguon(&pool, "equipment").await;
    let (sa, sb) = (Gia::moi(&[DAU, &["A1", "ÂM THANH", "LOA", "Loa một", "Sảnh A", "", ""]]), Gia::moi(&[DAU, &["B1", "ÂM THANH", "LOA", "Loa hai", "Sảnh B", "", ""]]));
    sync::run_rows(&pool, ad, &a, &sa.bang(), true).await.unwrap();
    sync::run_rows(&pool, ad, &b, &sb.bang(), true).await.unwrap();

    equipment::create(&pool, ad, &tb("N1", "Sảnh C", "Chưa đặt")).await.unwrap();
    ghi::tu_chay(&pool, &a, &sa).await.unwrap();
    ghi::tu_chay(&pool, &b, &sb).await.unwrap();
    assert_eq!((sa.so_lenh(), sb.so_lenh()), (0, 0), "chưa chọn file thì chưa ghi");

    sheet_sources::set_nhan(&pool, ad, a.id).await.unwrap();
    sheet_sources::set_nhan(&pool, ad, b.id).await.unwrap();
    assert_eq!(sheet_sources::nhan_dong_moi(&pool).await.unwrap(), [b.id], "mỗi loại một file");
    ghi::tu_chay(&pool, &a, &sa).await.unwrap();
    ghi::tu_chay(&pool, &b, &sb).await.unwrap();
    assert_eq!((sa.so_lenh(), sb.bang()[2][0].as_str()), (0, "N1"));
    let nguon_ghi: Option<Uuid> = sqlx::query_scalar("SELECT source_id FROM sheet_cho_ghi WHERE ma = 'N1'").fetch_one(&pool).await.unwrap();
    assert_eq!(nguon_ghi, Some(b.id));

    // Sửa A1: không biết nằm ở file nào nên không tự gán cho file nhận dòng mới; ghi vào B thì báo không thấy, vào A thì được
    let (id, v) = phien(&pool, "A1").await;
    equipment::update(&pool, ad, id, v, &EquipmentInput { name: "Loa một".into(), ..tb("", "Sảnh D", "Chưa đặt") }).await.unwrap();
    let x = chon(&pool).await;
    assert_eq!((x.len(), x[0].source_id), (1, None));
    let k = ghi::duyet(&pool, &b, &sb, chon(&pool).await, ad).await.unwrap();
    assert_eq!((k.da_ghi, k.loi.len()), (0, 1));
    assert!(k.loi[0].ends_with(ghi::KHONG_THAY_ID), "{k:?}");
    let k = ghi::duyet(&pool, &a, &sa, chon(&pool).await, ad).await.unwrap();
    assert_eq!((k.da_ghi, sa.bang()[1][4].as_str()), (1, "Sảnh D"));

    // Tắt file được chọn: còn một file thì file đó nhận
    sheet_sources::set_active(&pool, ad, b.id, false).await.unwrap();
    let nhan: Option<Uuid> = sqlx::query_scalar("SELECT nguon_nhan_dong('equipment')").fetch_one(&pool).await.unwrap();
    assert_eq!(nhan, Some(a.id));
}

/// 4a: ID bị sửa thẳng trên Sheet thì chưa thêm thiết bị, chờ Admin trả lời.
#[tokio::test]
async fn id_sua_tren_sheet() {
    use maintenance_dashboard::server::auth::users::{AuthUser, Role};
    use maintenance_dashboard::server::{doi_ma::chay, ghi_sheet::{ghi_bu, nghi_doi_id as nghi}};
    let Some((pool, ad)) = mo("id_sua_tren_sheet").await else { return };
    let me = AuthUser { id: ad, username: "quan_tri".into(), full_name: "Quản trị thử".into(), role: Role::Admin, must_change_password: false, department_id: None, xem_thu: false };
    let (ds, ls) = (nguon(&pool, "equipment").await, nguon(&pool, "maintenance_log").await);
    let hang = |m: &'static str, t: &'static str| vec![m, "ÂM THANH", "LOA", t, "Sảnh A", "", "6 tháng"].into_iter().map(String::from).collect::<Vec<_>>();
    let bang = |r: Vec<Vec<String>>| { let mut v = vec![DAU.iter().map(|s| s.to_string()).collect()]; v.extend(r); v };
    let dong_bo = |src: &SheetSourceRow, rows: Vec<Vec<String>>| {
        let (pool, src) = (pool.clone(), src.clone());
        async move { sync::run_rows(&pool, ad, &src, &rows, true).await.unwrap() }
    };
    let ma = || async { sqlx::query_scalar::<_, String>("SELECT code FROM equipment WHERE deleted_at IS NULL ORDER BY code").fetch_all(&pool).await.unwrap() };
    dong_bo(&ds, bang(vec![hang("A1", "Loa một"), hang("A2", "Loa hai"), hang("A3", "Loa ba"), hang("A4", "Loa bốn")])).await;
    let ngay = (auto_plan::today(&pool).await.unwrap() - Duration::days(9)).format("%d/%m/%Y").to_string();
    let so = |m: &str| vec![["NGÀY BẢO TRÌ", "ID THIẾT BỊ", "HÌNH THỨC", "NỘI DUNG BẢO TRÌ"].map(String::from).to_vec(), [ngay.as_str(), m, "Định kỳ", "Vệ sinh"].map(String::from).to_vec()];
    dong_bo(&ls, so("A1")).await;

    // A1 → B1, A2 → B2 trên Sheet; C9 là thiết bị mới thật
    let sau = || bang(vec![hang("B1", "Loa một"), hang("B2", "Loa hai"), hang("A3", "Loa ba"), hang("A4", "Loa bốn"), hang("C9", "Loa chín")]);
    let p = dong_bo(&ds, sau()).await;
    assert_eq!(p.new_rows, 1, "{}", p.message);
    assert!(p.message.contains("2 ID chờ xác nhận đổi ID"), "{}", p.message);
    assert_eq!(ma().await, ["A1", "A2", "A3", "A4", "C9"]);
    let v = nghi::dang_cho(&pool).await.unwrap();
    let bu = ghi_bu::so_voi(&pool, "equipment", &ghi_bu::khoa_cua(&sau(), 1, "equipment", &Default::default()).unwrap()).await.unwrap();
    assert_eq!(bu.tong, 0, "ID đang chờ xác nhận thì không mời ghi bù");
    assert_eq!(v.iter().map(|n| (n.ma_moi.as_str(), n.ung_vien.join(","))).collect::<Vec<_>>(), [("B1", "A1".to_string()), ("B2", "A2".to_string())]);

    // Lịch sử trên Sheet đã ghi ID mới trước khi Admin trả lời: vẫn đổi được
    dong_bo(&ls, so("B1")).await;
    let k = chay::tu_sheet(&pool, &me, "A1", "B1").await.unwrap();
    assert!(k.ok, "{}", k.message);
    nghi::xong(&pool, v[0].id.parse().unwrap(), ad, "DOI").await.unwrap();
    nghi::xong(&pool, v[1].id.parse().unwrap(), ad, "MOI").await.unwrap();
    let p = dong_bo(&ds, sau()).await;
    assert_eq!((p.new_rows, ma().await), (1, ["A2", "A3", "A4", "B1", "B2", "C9"].map(String::from).to_vec()));
    assert!(nghi::dang_cho(&pool).await.unwrap().is_empty());
    let p = dong_bo(&ls, so("B1")).await;
    assert_eq!(p.new_rows, 0);
    assert!(sqlx::query_scalar::<_, i64>("SELECT count(*) FROM maintenance_log_entries WHERE equipment_code = 'B1'").fetch_one(&pool).await.unwrap() >= 1);

    // Sửa ID rồi sửa lại như cũ trước khi trả lời: hết chờ
    let doi = |m: &'static str| bang(vec![hang("B1", "Loa một"), hang("B2", "Loa hai"), hang(m, "Loa ba"), hang("A4", "Loa bốn"), hang("C9", "Loa chín")]);
    dong_bo(&ds, doi("B3")).await;
    assert_eq!(nghi::dang_cho(&pool).await.unwrap().len(), 1);
    dong_bo(&ds, doi("A3")).await;
    assert!(nghi::dang_cho(&pool).await.unwrap().is_empty());
}

/// 6a: chỉ liệt kê dòng thêm trong app mà Sheet không có; chọn rồi mới vào hàng chờ.
#[tokio::test]
async fn ghi_bu_dong_chua_len_sheet() {
    use maintenance_dashboard::server::ghi_sheet::ghi_bu;
    let Some((pool, ad)) = mo("ghi_bu").await else { return };
    // Thêm tay từ trước khi có nguồn Google Sheet
    sqlx::query("INSERT INTO equipment_groups (name) VALUES ('ÂM THANH')").execute(&pool).await.unwrap();
    sqlx::query("INSERT INTO equipment (code, name, group_id, type_label, frequency_label) SELECT 'A2', 'Loa hai', id, 'LOA', 'Chưa đặt' FROM equipment_groups").execute(&pool).await.unwrap();
    for m in ["T1", "T2"] {
        equipment::create(&pool, ad, &tb(m, "Sảnh C", "Chưa đặt")).await.unwrap();
    }
    let ds = nguon(&pool, "equipment").await;
    let sheet = Gia::moi(&[DAU, &["A1", "ÂM THANH", "LOA", "Loa một", "Sảnh A", "", ""], &["A2", "ÂM THANH", "LOA", "Loa hai", "Sảnh A", "", ""]]);
    sync::run_rows(&pool, ad, &ds, &sheet.bang(), true).await.unwrap();
    sheet.o.lock().unwrap().remove(2);
    let tren = ghi_bu::khoa_cua(&sheet.bang(), 1, "equipment", &Default::default()).unwrap();
    let d = ghi_bu::so_voi(&pool, "equipment", &tren).await.unwrap();
    assert_eq!(d.ds.iter().map(|x| (x.ma.as_str(), x.tung_co)).collect::<Vec<_>>(), [("A2", true), ("T1", false), ("T2", false)]);
    let k = ghi_bu::ghi(&pool, ad, "equipment", &["T1".into(), "khong-co".into()]).await.unwrap();
    assert_eq!(k.message, "Đang ghi 1 dòng lên Google Sheet.");
    ghi::tu_chay(&pool, &ds, &sheet).await.unwrap();
    assert_eq!(sheet.bang().iter().map(|r| r[0].clone()).collect::<Vec<_>>(), ["ID THIẾT BỊ", "A1", "T1"]);
    let tren = ghi_bu::khoa_cua(&sheet.bang(), 1, "equipment", &Default::default()).unwrap();
    assert_eq!(ghi_bu::so_voi(&pool, "equipment", &tren).await.unwrap().tong, 2);
}

/// Dòng trống ID, trùng ID trên Sheet: ghi ID vào đúng ô rồi đồng bộ thì mọi dòng vào app (30/12/2026).
#[tokio::test]
async fn ghi_id_dong_chua_vao_app() {
    use maintenance_dashboard::server::doi_ma::thieu;
    let Some((pool, ad)) = mo("thieu").await else { return };
    let ds = nguon(&pool, "equipment").await;
    let sheet = Gia::moi(&[
        DAU,
        &["A1", "ÂM THANH", "LOA", "Loa một", "Sảnh A", "", ""],
        &["", "ÂM THANH", "LOA", "Loa hai", "Sảnh A", "", ""],
        &["A2", "ÂM THANH", "LOA", "Loa ba", "Sảnh A", "", ""],
        &["A2", "ÂM THANH", "MIXER", "Mixer", "Sảnh A", "", ""],
        &["A3", "ÂM THANH", "LOA", "Loa bốn", "Sảnh A", "", ""],
        &["A4", "ÂM THANH", "LOA", "Loa năm", "Sảnh A", "", ""],
    ]);
    let p = sync::run_rows(&pool, ad, &ds, &sheet.bang(), true).await.unwrap();
    assert_eq!((p.new_rows, p.error_rows), (3, 3), "dòng trùng ID cũng là dòng lỗi: {}", p.message);
    assert_eq!(thieu::dem(&pool).await.unwrap(), 3);

    let ma = Default::default();
    let mut bo = thieu::soi(&sheet.bang(), 1, &ma).unwrap().bo;
    thieu::chon_giu(&mut bo, &Default::default());
    thieu::goi_y("KT", &mut bo, vec!["A1".into(), "A2".into()]);
    let chon: Vec<_> = bo.iter().filter(|d| !d.ma_moi.is_empty()).cloned().collect();
    assert_eq!(chon.iter().map(|d| d.dong).collect::<Vec<_>>(), [3, 5], "một dòng giữ ID A2");

    // ID đã có, dòng đã đổi, ô công thức: không ghi ô nào
    let trong = std::collections::HashSet::new();
    let mut sai = chon.clone();
    sai[1].ma_moi = "a 1".into();
    assert!(thieu::ghi_mot(&sheet, &ds, &sai, &ma, &trong).await.unwrap_err().contains("đã có rồi"));
    let cam = std::collections::HashSet::from([maintenance_dashboard::server::import::text::khoa_id(&chon[0].ma_moi)]);
    assert!(thieu::ghi_mot(&sheet, &ds, &chon, &ma, &cam).await.unwrap_err().contains("đã có rồi"));
    sheet.dat(2, 3, "Loa khác");
    assert!(thieu::ghi_mot(&sheet, &ds, &chon, &ma, &trong).await.unwrap_err().contains("Dòng 3"));
    sheet.dat(2, 3, "Loa hai");
    assert_eq!(sheet.so_lenh(), 0);

    // Mất câu trả lời giữa đường: đọc lại thấy đã ghi thì là xong
    let truoc = sheet.bang();
    *sheet.mat_tra_loi.lock().unwrap() = true;
    thieu::ghi_mot(&sheet, &ds, &chon, &ma, &trong).await.unwrap();
    let mut mong = truoc;
    (mong[2][0], mong[4][0]) = (chon[0].ma_moi.clone(), chon[1].ma_moi.clone());
    assert_eq!(sheet.bang(), mong, "chỉ hai ô ID đổi");
    thieu::ghi_nhat_ky(&pool, ad, ds.id, &chon).await.unwrap();

    let p = sync::run_rows(&pool, ad, &ds, &sheet.bang(), true).await.unwrap();
    assert_eq!((p.new_rows, p.error_rows, p.total_rows), (3, 0, 6));
    assert_eq!(thieu::dem(&pool).await.unwrap(), 0);
}

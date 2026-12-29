//! Quét mã QR: tìm mã trong mẫu, ghi lịch sử quét, trả các form người quét được dùng.

use sqlx::types::{Json, Uuid};
use sqlx::PgPool;

use crate::api::export::urlencode;
use crate::api::quet_qr::{Quet, FORM, SUA_TB};
use crate::server::auth::users::AuthUser;
use crate::server::databases::{lookup::THIET_BI, routing};
use crate::server::ma_thiet_bi::BangMa;

pub const CAU_TAT: &str = "Mã QR này đang tắt.";

/// (mã, tên, đang tắt)
pub type DongMa = (String, String, bool);
/// (id, tên mẫu, đã xóa, đang tắt, form có sẵn, form tự tạo)
type HangMau = (Uuid, String, bool, bool, Vec<String>, Json<Vec<(String, String, Option<bool>)>>);

/// Dòng của mã vừa quét trong mẫu, và mọi ID của thiết bị. Tem in trước khi đổi ID: tìm theo mọi ID, đúng chữ trên tem trước.
/// Các câu chạy cùng lúc: database ở xa thì mỗi câu nối tiếp là thêm một lần chờ (L072).
pub async fn tim_ma(pool: &PgPool, mau: &str, ma: &str) -> Result<(Option<DongMa>, Vec<String>), sqlx::Error> {
    const LAY: &str = "SELECT x.ma, x.ten, EXISTS (SELECT 1 FROM qr_tat t WHERE t.mau_id = x.mau_id AND t.ma = x.ma) FROM qr_ma x JOIN qr_mau m ON m.id = x.mau_id WHERE m.ma_ngan = $1 AND";
    let cau = format!("{LAY} x.ma = $2");
    let dung = sqlx::query_as::<_, DongMa>(&cau).bind(mau).bind(ma).fetch_optional(pool);
    let (dung, bang) = tokio::try_join!(dung, BangMa::doc(pool))?;
    let moi_ma = bang.moi_ma(ma);
    if dung.is_some() || moi_ma.len() < 2 {
        return Ok((dung, moi_ma));
    }
    let khac = sqlx::query_as(&format!("{LAY} upper(x.ma) = ANY($2) LIMIT 1")).bind(mau).bind(&moi_ma).fetch_optional(pool).await?;
    Ok((khac, moi_ma))
}

/// Một lần quét để ghi lịch sử.
pub struct LanQuet {
    mau: Uuid,
    ma: String,
    ten: String,
    nguoi: Option<Uuid>,
    ten_nguoi: String,
}

/// Mở lại trang trong vòng 1 phút thì vẫn tính là một lần quét.
pub async fn ghi(pool: &PgPool, l: &LanQuet) -> Result<(), sqlx::Error> {
    sqlx::query("INSERT INTO qr_quet (mau_id, ma, ten, nguoi_id, nguoi) SELECT $1, $2, $3, $4, $5 WHERE NOT EXISTS (SELECT 1 FROM qr_quet WHERE luc > now() - interval '1 minute' AND mau_id = $1 AND ma = $2 AND nguoi_id IS NOT DISTINCT FROM $4)")
        .bind(l.mau)
        .bind(&l.ma)
        .bind(&l.ten)
        .bind(l.nguoi)
        .bind(&l.ten_nguoi)
        .execute(pool)
        .await?;
    Ok(())
}

/// Tìm rồi ghi lịch sử. Trang quét trả lời trước, ghi sau: `api/quet_qr.rs`.
pub async fn quet(pool: &PgPool, me: Option<&AuthUser>, mau: &str, ma: &str, duoc: &[&str]) -> Result<Quet, sqlx::Error> {
    let (k, l) = tim(pool, me, mau, ma, duoc).await?;
    if let Some(l) = l {
        ghi(pool, &l).await?;
    }
    Ok(k)
}

/// `me` = `None` khi chưa đăng nhập. `duoc` = khóa các form có sẵn người này có quyền.
pub async fn tim(pool: &PgPool, me: Option<&AuthUser>, mau: &str, ma: &str, duoc: &[&str]) -> Result<(Quet, Option<LanQuet>), sqlx::Error> {
    let loi = |s: &str, tat: bool| Ok::<_, sqlx::Error>((Quet { loi: s.into(), ma: ma.chars().take(100).collect(), tat, ..Default::default() }, None));
    let r = sqlx::query_as::<_, HangMau>(
        "SELECT m.id, m.ten, m.da_xoa, m.tat, ARRAY(SELECT jsonb_array_elements_text(m.cau_hinh->'form')), \
         (SELECT coalesce(json_agg(json_build_array(f.id, f.ten, (g->>'dang_nhap')::boolean) ORDER BY stt), '[]') \
          FROM jsonb_array_elements(coalesce(m.cau_hinh->'form_tt', '[]')) WITH ORDINALITY AS x (g, stt) JOIN qr_form f ON f.id::text = g->>'id' AND NOT f.da_xoa AND f.mau_id = m.id) \
         FROM qr_mau m WHERE m.ma_ngan = $1",
    )
    .bind(mau)
    .fetch_optional(pool);
    let o_thiet_bi = routing::pool_or(THIET_BI, pool);
    let thiet_bi = |ds: Vec<String>| sqlx::query_as::<_, (Uuid, String)>("SELECT id, code FROM equipment WHERE deleted_at IS NULL AND upper(code) = ANY($1)").bind(ds).fetch_optional(&o_thiet_bi);
    let ky_thuat = async { match me { Some(m) if duoc.contains(&SUA_TB) => crate::server::nguoi_ho_tro::la_ky_thuat(pool, m).await, _ => Ok(false) } };
    let (r, (dong, moi_ma), mut tb, ky_thuat) = tokio::try_join!(r, tim_ma(pool, mau, ma), thiet_bi(vec![ma.to_uppercase()]), ky_thuat)?;
    let Some((id, ten_mau, da_xoa, tat, form, Json(tu_tao))) = r else { return loi("Mã QR này không thuộc app.", false) };
    if da_xoa {
        return loi("Mẫu của mã QR này đã bị xóa.", false);
    }
    if tat {
        return loi(CAU_TAT, true);
    }
    let tong = form.len() + tu_tao.len();
    let tu_tao: Vec<(String, String, bool)> = tu_tao.into_iter().filter(|f| me.is_some() || f.2 == Some(false)).map(|(id, ten, d)| (id, ten, d == Some(false))).collect();
    if me.is_none() && tu_tao.is_empty() {
        return loi("Cần đăng nhập để dùng mã này.", false);
    }
    let Some((ma, ten, tat)) = dong else { return loi("Mã này không còn trong danh sách của mẫu.", false) };
    if tat {
        return loi(CAU_TAT, true);
    }
    // Thiết bị đã đổi ID: tìm lại theo mọi ID
    if moi_ma.len() > 1 {
        tb = thiet_bi(moi_ma).await?;
    }
    // Admin đang xem thử thì không ghi dưới tên người đó
    let lan = (!me.is_some_and(|m| m.xem_thu)).then(|| LanQuet { mau: id, ma: ma.clone(), ten: ten.clone(), nguoi: me.map(|m| m.id), ten_nguoi: me.map_or("Không đăng nhập", |m| m.username.as_str()).into() });
    let ten_co_san: Vec<&str> = FORM.iter().filter(|f| form.iter().any(|x| x == f.0)).map(|f| f.1).collect();
    let form: Vec<(String, String)> = FORM
        .iter()
        .filter(|f| form.iter().any(|x| x == f.0) && (duoc.contains(&f.0) || (f.0 == "bao_sua" && ky_thuat)))
        .filter_map(|f| {
            let (tb_id, code) = tb.as_ref()?;
            // Kỹ thuật tự ghi lần sửa chữa; bộ phận khác gửi yêu cầu (người dùng 29/12/2026)
            if f.0 == "bao_sua" && ky_thuat {
                return Some(("Sửa chữa thiết bị".to_string(), format!("/maintenance/repairs?them={}", urlencode(code))));
            }
            let href = match f.0 {
                "bao_sua" => format!("/sua-chua?bao-hong={tb_id}"),
                _ => format!("/maintenance/history?them={}", urlencode(code)),
            };
            Some((f.1.to_string(), href))
        })
        .collect();
    // Không có form nào để hiện thì nói đúng lý do, không gom hết vào "chưa có quyền" (L068)
    let loi = match () {
        _ if !form.is_empty() || !tu_tao.is_empty() => String::new(),
        _ if ten_co_san.is_empty() => format!("Mẫu “{ten_mau}” chưa có form nào. Admin, Người quản trị mở Tool hỗ trợ › Tạo mã QR code trên máy tính, tạo form hoặc chọn form cho mẫu."),
        _ if tb.is_none() => "Mã này không có trong Danh sách thiết bị nên chưa mở được form.".to_string(),
        _ => format!("Tài khoản này chưa có quyền dùng: {}. Nhờ Admin mở quyền ở Cài đặt.", ten_co_san.join(", ")),
    };
    let can_dang_nhap = if me.is_some() { 0 } else { tong - tu_tao.len() };
    Ok((Quet { loi, mau: ten_mau, ma, ten, form, tu_tao, da_dang_nhap: me.is_some(), can_dang_nhap, tat: false }, lan))
}

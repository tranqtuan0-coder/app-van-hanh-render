//! Quét mã QR: tìm mã trong mẫu, ghi lịch sử quét, trả các form người quét được dùng.

use sqlx::types::Uuid;
use sqlx::PgPool;

use crate::api::export::urlencode;
use crate::api::quet_qr::{Quet, FORM};
use crate::server::auth::users::AuthUser;
use crate::server::databases::{lookup::THIET_BI, routing};
use crate::server::ma_thiet_bi::BangMa;

pub const CAU_TAT: &str = "Mã QR này đang tắt.";

/// `me` = `None` khi chưa đăng nhập. `duoc` = khóa các form có sẵn người này có quyền.
pub async fn quet(pool: &PgPool, me: Option<&AuthUser>, mau: &str, ma: &str, duoc: &[&str]) -> Result<Quet, sqlx::Error> {
    let loi = |s: &str| Ok::<_, sqlx::Error>(Quet { loi: s.into(), ma: ma.chars().take(100).collect(), ..Default::default() });
    let r: Option<(Uuid, String, bool, bool, Vec<String>)> =
        sqlx::query_as("SELECT id, ten, da_xoa, tat, ARRAY(SELECT jsonb_array_elements_text(cau_hinh->'form')) FROM qr_mau WHERE ma_ngan = $1").bind(mau).fetch_optional(pool).await?;
    let Some((id, ten_mau, da_xoa, tat, form)) = r else { return loi("Mã QR này không thuộc app.") };
    if da_xoa {
        return loi("Mẫu của mã QR này đã bị xóa.");
    }
    if tat {
        return Ok(Quet { tat: true, ..loi(CAU_TAT)? });
    }
    let tu_tao: Vec<(Uuid, String, Option<bool>)> = sqlx::query_as(
        "SELECT f.id, f.ten, (g->>'dang_nhap')::boolean FROM qr_mau m, jsonb_array_elements(coalesce(m.cau_hinh->'form_tt', '[]')) WITH ORDINALITY AS x (g, stt) \
         JOIN qr_form f ON f.id::text = g->>'id' AND NOT f.da_xoa WHERE m.id = $1 AND f.mau_id = $1 ORDER BY stt",
    )
    .bind(id)
    .fetch_all(pool)
    .await?;
    let tong = form.len() + tu_tao.len();
    let tu_tao: Vec<(String, String, bool)> = tu_tao.into_iter().filter(|f| me.is_some() || f.2 == Some(false)).map(|(id, ten, d)| (id.to_string(), ten, d == Some(false))).collect();
    if me.is_none() && tu_tao.is_empty() {
        return loi("Cần đăng nhập để dùng mã này.");
    }
    // Tem in trước khi đổi ID: tìm theo mọi ID của thiết bị, đúng chữ trên tem trước
    let moi_ma = BangMa::doc(pool).await?.moi_ma(ma);
    let r = sqlx::query_as::<_, (String, String, bool)>("SELECT ma, ten, EXISTS (SELECT 1 FROM qr_tat t WHERE t.mau_id = $1 AND t.ma = qr_ma.ma) FROM qr_ma WHERE mau_id = $1 AND (ma = $2 OR upper(ma) = ANY($3)) ORDER BY ma = $2 DESC LIMIT 1");
    let Some((ma, ten, tat)) = r.bind(id).bind(ma).bind(if moi_ma.len() > 1 { &moi_ma[..] } else { &[] }).fetch_optional(pool).await? else {
        return loi("Mã này không còn trong danh sách của mẫu.");
    };
    if tat {
        return Ok(Quet { tat: true, ..loi(CAU_TAT)? });
    }
    // Mở lại trang trong vòng 1 phút thì vẫn tính là một lần quét. Admin đang xem thử thì không ghi dưới tên người đó
    if !me.is_some_and(|m| m.xem_thu) {
        sqlx::query("INSERT INTO qr_quet (mau_id, ma, ten, nguoi_id, nguoi) SELECT $1, $2, $3, $4, $5 WHERE NOT EXISTS (SELECT 1 FROM qr_quet WHERE luc > now() - interval '1 minute' AND mau_id = $1 AND ma = $2 AND nguoi_id IS NOT DISTINCT FROM $4)")
            .bind(id)
            .bind(&ma)
            .bind(&ten)
            .bind(me.map(|m| m.id))
            .bind(me.map_or("Không đăng nhập", |m| m.username.as_str()))
            .execute(pool)
            .await?;
    }
    let ten_co_san: Vec<&str> = FORM.iter().filter(|f| form.iter().any(|x| x == f.0)).map(|f| f.1).collect();
    let tb: Option<(Uuid, String)> = sqlx::query_as("SELECT id, code FROM equipment WHERE deleted_at IS NULL AND upper(code) = ANY($1)").bind(if moi_ma.len() > 1 { moi_ma } else { vec![ma.to_uppercase()] }).fetch_optional(&routing::pool_or(THIET_BI, pool)).await?;
    let form: Vec<(String, String)> = FORM
        .iter()
        .filter(|f| form.iter().any(|x| x == f.0) && duoc.contains(&f.0))
        .filter_map(|f| {
            let (tb_id, code) = tb.as_ref()?;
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
    Ok(Quet { loi, mau: ten_mau, ma, ten, form, tu_tao, da_dang_nhap: me.is_some(), can_dang_nhap, tat: false })
}

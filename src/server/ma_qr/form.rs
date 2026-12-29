//! Form tự tạo của mẫu QR: kiểm nguồn, ô và nơi lưu; lưu thành từng bản.

use std::collections::BTreeMap;

use sqlx::types::{Json, Uuid};
use sqlx::PgPool;

use super::form_ghi;
use super::form_doc::{cot_can, rut, vi_tri, Rut};
use super::mau::{self, doc_nguon};
use crate::server::auth::users::AuthUser;
use crate::server::chuyen_doi::nguon::ma_moi;
use crate::tool::kieu::KetQua;
use crate::tool::kieu_form::*;
use crate::tool::kieu_qr::{FormGan, MucKiem};

/// (id, tên, bản, người, lúc, số đã gửi, nơi lưu, số dòng chờ ghi, lỗi ghi, mã tra cứu, tên mẫu)
type HangForm = (Uuid, String, i32, String, String, i64, Json<Luu>, i64, String, String, String);

const LAY: &str = "SELECT f.id, f.ten, f.ban, f.nguoi, to_char(f.luc AT TIME ZONE 'Asia/Ho_Chi_Minh', 'DD/MM/YYYY HH24:MI'), \
    (SELECT count(*) FROM qr_form_gui g WHERE g.form_id = f.id), coalesce(f.cau_hinh->'luu', '{}'), \
    (SELECT count(*) FROM qr_form_gui g WHERE g.form_id = f.id AND g.ghi IN ('cho', 'thu')), coalesce(x.loi, ''), coalesce(x.ma_loi, ''), m.ten \
    FROM qr_form f JOIN qr_mau m ON m.id = f.mau_id LEFT JOIN qr_form_ghi x ON x.form_id = f.id WHERE";

fn dong_form((id, ten, ban, nguoi, luc, so_gui, luu, cho, loi, ma_loi, mau): HangForm) -> (FormDong, String) {
    let noi = if luu.noi == Noi::App { String::new() } else { format!("{} · {}", luu.noi.ten(), luu.nguon.ten) };
    (FormDong { id: id.to_string(), ten, ban, nguoi, luc, so_gui, noi, cho, loi, ma_loi }, mau)
}

/// Form còn dùng của một mẫu.
pub async fn cac_form(pool: &PgPool, mau: &str) -> Result<Vec<FormDong>, sqlx::Error> {
    let Ok(mau) = Uuid::parse_str(mau) else { return Ok(Vec::new()) };
    let r: Vec<HangForm> = sqlx::query_as(&format!("{LAY} f.mau_id = $1 AND NOT f.da_xoa ORDER BY lower(f.ten)")).bind(mau).fetch_all(pool).await?;
    Ok(r.into_iter().map(|r| dong_form(r).0).collect())
}

/// Một form (kể cả đã xóa) và tên mẫu.
pub async fn dong(pool: &PgPool, form: Uuid) -> Result<Option<(FormDong, String)>, sqlx::Error> {
    let r: Option<HangForm> = sqlx::query_as(&format!("{LAY} f.id = $1")).bind(form).fetch_optional(pool).await?;
    Ok(r.map(dong_form))
}

/// Cài đặt hiện tại của form, hoặc của một bản cũ.
pub async fn mot(pool: &PgPool, id: &str, ban: Option<i32>) -> Result<Option<FormChiTiet>, sqlx::Error> {
    let Ok(ma) = Uuid::parse_str(id) else { return Ok(None) };
    let r: Option<(Uuid, String, String, i32, Json<CauHinhForm>)> =
        sqlx::query_as("SELECT m.id, m.ten, b.ten, b.ban, b.cau_hinh FROM qr_form f JOIN qr_mau m ON m.id = f.mau_id JOIN qr_form_ban b ON b.form_id = f.id AND b.ban = coalesce($2, f.ban) WHERE f.id = $1").bind(ma).bind(ban).fetch_optional(pool).await?;
    Ok(r.map(|(mau, ten_mau, ten, ban, c)| FormChiTiet { id: id.into(), mau: mau.to_string(), ten_mau, ten, ban, cau_hinh: c.0 }))
}

pub struct DaKiem {
    pub kq: KiemForm,
    mau: Uuid,
    cau_hinh: CauHinhForm,
}

/// Cấp mã cho ô và nguồn mới; không dùng lại mã của ô đã bỏ, vì dữ liệu đã gửi ghi theo mã ô.
fn cap_ma(ch: &mut CauHinhForm, da_co: &[String]) {
    let so = |s: &str| s.get(1..).and_then(|s| s.parse::<u32>().ok()).unwrap_or(0);
    let mut lon = ch.o.iter().map(|o| so(&o.ma)).chain(da_co.iter().map(|m| so(m))).max().unwrap_or(0);
    let mut dung: Vec<String> = Vec::new();
    for o in &mut ch.o {
        // Chỉ nhận mã đúng dạng app cấp, không trùng
        if o.ma.is_empty() || o.ma != format!("o{}", so(&o.ma)) || dung.contains(&o.ma) {
            lon += 1;
            let cu = std::mem::replace(&mut o.ma, format!("o{lon}"));
            // Cách ghép cột đi theo ô
            if let Some(c) = ch.luu.ghep.remove(&cu) {
                ch.luu.ghep.insert(o.ma.clone(), c);
            }
        }
        dung.push(o.ma.clone());
    }
}

/// Kiểm toàn bộ trước khi lưu: tên, từng nguồn, các ô, ghi thử rồi bỏ. `id` rỗng = form mới.
pub async fn kiem(pool: &PgPool, me: &AuthUser, quyen: &[String], mau_id: &str, id: &str, ten: &str, cau_hinh: &CauHinhForm) -> Result<DaKiem, sqlx::Error> {
    let mut ch = cau_hinh.clone();
    let mut muc: Vec<MucKiem> = Vec::new();
    let mut them = |ok: bool, ten: &str, chi_tiet: String| muc.push(MucKiem { ok, ten: ten.into(), chi_tiet });
    let ten = ten.trim();
    let hong = |chi_tiet: &str| DaKiem { kq: KiemForm { muc: vec![MucKiem { ok: false, ten: "Mẫu QR".into(), chi_tiet: chi_tiet.into() }], ..Default::default() }, mau: Uuid::nil(), cau_hinh: CauHinhForm::default() };
    let Some(mau) = mau::mot(pool, mau_id, None).await?.filter(|m| !m.da_xoa) else { return Ok(hong("Không tìm thấy mẫu này.")) };
    let mid = Uuid::parse_str(&mau.id).unwrap_or_default();
    let fid = Uuid::parse_str(id).ok();
    if !id.is_empty() {
        let dung: bool = sqlx::query_scalar("SELECT EXISTS (SELECT 1 FROM qr_form WHERE id = $1 AND mau_id = $2)").bind(fid).bind(mid).fetch_one(pool).await?;
        if !dung {
            return Ok(hong("Không tìm thấy form này trong mẫu."));
        }
    }

    let trung: bool = sqlx::query_scalar("SELECT EXISTS (SELECT 1 FROM qr_form WHERE mau_id = $1 AND NOT da_xoa AND lower(ten) = lower($2) AND id::text <> $3)").bind(mid).bind(ten).bind(id).fetch_one(pool).await?;
    match ten {
        "" => them(false, "Tên form", "Chưa đặt tên.".into()),
        t if t.chars().count() > 100 => them(false, "Tên form", "Tên dài quá 100 ký tự.".into()),
        _ if trung => them(false, "Tên form", "Mẫu này đã có form khác cùng tên.".into()),
        t => them(true, "Tên form", t.into()),
    }

    for o in &mut ch.o {
        o.ten = o.ten.split_whitespace().collect::<Vec<_>>().join(" ");
        o.chon = o.chon.iter().map(|c| c.trim().to_string()).filter(|c| !c.is_empty()).collect();
    }
    let da_co: Vec<String> = sqlx::query_scalar("SELECT DISTINCT o->>'ma' FROM qr_form_ban b, jsonb_array_elements(b.cau_hinh->'o') o WHERE b.form_id = $1").bind(fid).fetch_all(pool).await?;
    cap_ma(&mut ch, &da_co);
    let loi = ch.loi_o();
    if loi.is_empty() {
        them(true, "Các ô", format!("{} ô, {} ô nhập", ch.o.len(), ch.o.iter().filter(|o| o.loai.la_nhap()).count()));
    } else {
        them(false, "Các ô", loi.join(" "));
    }

    // Đọc từng nguồn, thử đúng các cột form cần, đếm mã có dữ liệu
    let ma: Vec<(String, String)> = sqlx::query_as("SELECT ma, ten FROM qr_ma WHERE mau_id = $1 ORDER BY stt").bind(mid).fetch_all(pool).await?;
    if ch.nguon.len() > NGUON_THEM_TOI_DA {
        them(false, "Nguồn đọc", format!("Tối đa {NGUON_THEM_TOI_DA} nguồn thêm."));
        ch.nguon.truncate(NGUON_THEM_TOI_DA);
    }
    // Nguồn thêm phải có mã riêng; mã rỗng là nguồn mã của mẫu
    if ch.nguon.iter().enumerate().any(|(i, n)| n.ma.is_empty() || ch.nguon[..i].iter().any(|x| x.ma == n.ma)) {
        return Ok(hong("Nguồn đọc không hợp lệ. Tải lại trang rồi thử lại."));
    }
    let goc = NguonGhep { ma: String::new(), nguon: mau.cau_hinh.nguon.clone(), cot_ma: mau.cau_hinh.cot_ma.clone() };
    let mut da_doc: BTreeMap<String, Rut> = BTreeMap::new();
    let cac: Vec<NguonGhep> = std::iter::once(goc).chain(ch.nguon.iter().cloned()).collect();
    for (i, g) in cac.iter().enumerate() {
        let can = cot_can(&ch.o, &g.ma);
        let nhan = if i == 0 { "Nguồn mã của mẫu".to_string() } else { format!("Nguồn thêm {i}") };
        // Nguồn mã đã kiểm khi lưu mẫu, form không lấy cột nào ở đó thì khỏi đọc lại
        if i == 0 && can.is_empty() {
            continue;
        }
        let r = match doc_nguon(pool, me, quyen, &g.nguon, false).await {
            Ok(n) => {
                if i > 0 {
                    ch.nguon[i - 1].nguon.ten = n.ten.clone();
                }
                rut(&n, &g.cot_ma, &can).map(|r| (r, n.ten.clone()))
            }
            Err(e) => Err(e),
        };
        match r {
            Ok((r, ten_nguon)) => {
                let co = ma.iter().filter(|m| r.co(&m.0)).count();
                them(co > 0, &nhan, format!("Đọc được {ten_nguon}, {co} trên {} mã có dữ liệu", ma.len()));
                da_doc.insert(g.ma.clone(), r);
            }
            Err(e) => them(false, &nhan, e),
        }
    }

    // Ghi thử một dòng rồi bỏ
    let thu = async {
        let mut tx = pool.begin().await?;
        let f = match fid {
            Some(f) => f,
            None => sqlx::query_scalar("INSERT INTO qr_form (mau_id, ten, cau_hinh, nguoi) VALUES ($1, $2, '{}', $3) RETURNING id").bind(mid).bind(format!("thử {}", ma_moi())).bind(&me.username).fetch_one(&mut *tx).await?,
        };
        sqlx::query("INSERT INTO qr_form_gui (id, form_id, ban, ma, ten, gia_tri, nguoi) VALUES ($1, $2, 0, 'thử', '', '{}', $3)").bind(ma_moi()).bind(f).bind(&me.username).execute(&mut *tx).await?;
        tx.rollback().await
    };
    match thu.await {
        Ok(()) => them(true, "Lưu trong app", "Ghi thử 1 dòng vào database của app rồi bỏ".into()),
        Err(e) => {
            tracing::error!("form mã QR, ghi thử: {e}");
            them(false, "Lưu trong app", "Không ghi thử được. Thử lại sau.".into());
        }
    }
    if ch.luu.noi == Noi::App {
        ch.luu = Luu::default();
    } else {
        // Bỏ cách ghép của ô không còn trên form
        let muc: Vec<String> = ch.cac_muc_ghi().into_iter().map(|m| m.0).collect();
        ch.luu.ghep.retain(|k, _| muc.contains(k));
        match form_ghi::kiem(pool, &mut ch).await? {
            Ok(m) => them(true, "Nơi lưu", m),
            Err(m) => them(false, "Nơi lưu", m),
        }
    }

    // Xem trước bằng mã đầu tiên có dữ liệu ở mọi nguồn, không có thì mã đầu tiên
    let mau_ma = ma.iter().find(|m| da_doc.values().all(|r| r.co(&m.0))).or(ma.first()).cloned().unwrap_or_default();
    let khoa = [mau_ma.0.to_uppercase()];
    let o = ch.o.iter().map(|o| match da_doc.get(&o.nguon) {
        Some(r) if !o.loai.la_nhap() => r.lay(o, &khoa),
        _ => OMo { o: o.clone(), ..Default::default() },
    });
    let xem = MoForm { ten_form: ten.into(), ma: mau_ma.0.clone(), ten: mau_ma.1.clone(), o: o.collect(), ..Default::default() };
    let kq = KiemForm { dat: muc.iter().all(|m| m.ok), muc, xem };
    Ok(DaKiem { kq, mau: mid, cau_hinh: ch })
}

/// Lưu sau khi kiểm đạt, giữ thêm một bản.
pub async fn luu(pool: &PgPool, me: &AuthUser, id: &str, ten: &str, k: DaKiem, tu_ban: &str, dang_nhap: Option<bool>) -> Result<KetQua, sqlx::Error> {
    if !k.kq.dat {
        let sai: Vec<String> = k.kq.muc.iter().filter(|m| !m.ok).map(|m| format!("{}: {}", m.ten, m.chi_tiet)).collect();
        return Ok(KetQua::loi(format!("Chưa lưu. {}", sai.join(" "))));
    }
    if id.is_empty() && dang_nhap.is_none() {
        return Ok(KetQua::loi("Chưa lưu. Chưa chọn đăng nhập."));
    }
    let (ten, tu_ban) = (ten.trim(), tu_ban.chars().take(120).collect::<String>());
    let mut tx = pool.begin().await?;
    let (form, ban, viec): (Uuid, i32, &str) = if id.is_empty() {
        let f = sqlx::query_scalar("INSERT INTO qr_form (mau_id, ten, cau_hinh, nguoi_id, nguoi) VALUES ($1, $2, $3, $4, $5) RETURNING id").bind(k.mau).bind(ten).bind(Json(&k.cau_hinh)).bind(me.id).bind(&me.username).fetch_one(&mut *tx).await?;
        (f, 1, if tu_ban.is_empty() { "tao" } else { "sao" })
    } else {
        let r: Option<(Uuid, i32)> = sqlx::query_as("UPDATE qr_form SET ten = $3, cau_hinh = $4, nguoi_id = $5, nguoi = $6, luc = now(), ban = ban + 1, da_xoa = false WHERE id::text = $1 AND mau_id = $2 RETURNING id, ban")
            .bind(id)
            .bind(k.mau)
            .bind(ten)
            .bind(Json(&k.cau_hinh))
            .bind(me.id)
            .bind(&me.username)
            .fetch_optional(&mut *tx)
            .await?;
        let Some((f, ban)) = r else { return Ok(KetQua::loi("Không tìm thấy form này.")) };
        (f, ban, if tu_ban.is_empty() { "sua" } else { "khoi_phuc" })
    };
    sqlx::query("INSERT INTO qr_form_ban (form_id, ban, mau_id, ten, cau_hinh, viec, tu_ban, nguoi) VALUES ($1, $2, $3, $4, $5, $6, $7, $8)").bind(form).bind(ban).bind(k.mau).bind(ten).bind(Json(&k.cau_hinh)).bind(viec).bind(tu_ban).bind(&me.username).execute(&mut *tx).await?;
    if id.is_empty() {
        gan_vao_mau(&mut tx, k.mau, form, ten, dang_nhap, &me.username).await?;
    }
    tx.commit().await?;
    Ok(KetQua::xong(format!("Đã lưu form “{ten}”, bản {ban}."), form.to_string()))
}

/// Form mới lưu xong là quét thấy ngay (L068), theo lựa chọn đăng nhập của người tạo (chốt 17/12, 24/12/2026).
async fn gan_vao_mau(c: &mut sqlx::PgConnection, mau: Uuid, form: Uuid, ten: &str, dang_nhap: Option<bool>, nguoi: &str) -> Result<(), sqlx::Error> {
    let gan = FormGan { id: form.to_string(), ten: ten.into(), dang_nhap };
    sqlx::query(
        "WITH m AS (UPDATE qr_mau SET ban = ban + 1, nguoi = $3, luc = now(), cau_hinh = jsonb_set(cau_hinh, '{form_tt}', coalesce(cau_hinh->'form_tt', '[]') || $2) WHERE id = $1 RETURNING id, ban, ten, cau_hinh) \
         INSERT INTO qr_ban (mau_id, ban, ten, cau_hinh, viec, nguoi) SELECT id, ban, ten, cau_hinh, 'sua', $3 FROM m",
    )
    .bind(mau)
    .bind(Json(vec![gan]))
    .bind(nguoi)
    .execute(c)
    .await?;
    Ok(())
}

/// Xóa chỉ là đánh dấu: dữ liệu đã gửi và các bản vẫn còn.
pub async fn xoa(pool: &PgPool, me: &AuthUser, id: &str) -> Result<KetQua, sqlx::Error> {
    let ten: Option<String> = sqlx::query_scalar(
        "WITH f AS (UPDATE qr_form SET da_xoa = true, ban = ban + 1, nguoi = $2, luc = now() WHERE id::text = $1 AND NOT da_xoa RETURNING id, ban, mau_id, ten, cau_hinh) \
         INSERT INTO qr_form_ban (form_id, ban, mau_id, ten, cau_hinh, viec, nguoi) SELECT id, ban, mau_id, ten, cau_hinh, 'xoa', $2 FROM f RETURNING ten",
    )
    .bind(id)
    .bind(&me.username)
    .fetch_optional(pool)
    .await?;
    Ok(ten.map_or_else(|| KetQua::loi("Form này đã xóa trước đó."), |t| KetQua::xong(format!("Đã xóa form “{t}”. Dữ liệu đã gửi vẫn giữ. Mở lại được trong Lịch sử mã đã tạo."), "")))
}

/// Kiểm các form tự tạo gắn vào mẫu khi lưu mẫu: (tên, đạt, chi tiết). Điền luôn tên hiện tại của form.
pub async fn kiem_gan(pool: &PgPool, mau: &str, gan: &mut Vec<FormGan>, cot_nguon: &[String]) -> Result<Vec<(String, bool, String)>, sqlx::Error> {
    let mut ra = Vec::new();
    let mut da: Vec<String> = Vec::new();
    gan.retain(|g| !da.contains(&g.id) && { da.push(g.id.clone()); true });
    for g in gan {
        let r: Option<(String, bool, Json<CauHinhForm>)> = sqlx::query_as("SELECT ten, da_xoa, cau_hinh FROM qr_form WHERE id::text = $1 AND mau_id::text = $2").bind(&g.id).bind(mau).fetch_optional(pool).await?;
        let Some((ten, da_xoa, ch)) = r else {
            ra.push((if g.ten.is_empty() { "Form tự tạo".into() } else { g.ten.clone() }, false, "Form không thuộc mẫu này. Bỏ form khỏi mẫu.".into()));
            continue;
        };
        g.ten = ten;
        let cot = cot_can(&ch.o, "").iter().find_map(|c| vi_tri(cot_nguon, c).err());
        let (ok, ct) = match (da_xoa, g.dang_nhap, cot) {
            (true, ..) => (false, "Form đã xóa. Khôi phục form hoặc bỏ khỏi mẫu.".into()),
            (_, None, _) => (false, "Chưa chọn đăng nhập.".into()),
            (_, _, Some(e)) if !cot_nguon.is_empty() => (false, format!("Form đang dùng nguồn mã cũ: {e} Sửa form trước.")),
            (_, Some(true), _) => (true, "Bắt buộc đăng nhập".into()),
            (_, Some(false), _) => (true, "Không cần đăng nhập: ai có mã cũng xem và gửi được".into()),
        };
        ra.push((g.ten.clone(), ok, ct));
    }
    Ok(ra)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ma_o_khong_dung_lai() {
        let o = |m: &str| O { ma: m.into(), ..Default::default() };
        let mut c = CauHinhForm { o: vec![o("o2"), o(""), o("o2"), o("<x>"), o("o1")], ..Default::default() };
        cap_ma(&mut c, &["o7".into()]);
        assert_eq!(c.o.iter().map(|o| o.ma.as_str()).collect::<Vec<_>>(), ["o2", "o8", "o9", "o10", "o1"]);
        let mut c = CauHinhForm { o: vec![o("m1"), o("o1")], ..Default::default() };
        c.luu.ghep = [("m1".to_string(), Some("A".to_string())), ("o1".to_string(), None)].into();
        cap_ma(&mut c, &[]);
        assert_eq!(c.luu.ghep, [("o2".to_string(), Some("A".to_string())), ("o1".to_string(), None)].into());
    }
}

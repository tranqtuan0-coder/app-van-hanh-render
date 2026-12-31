//! Chọn ảnh, nén ngay trên trình duyệt (cạnh dài tối đa 1600 px, JPEG chất lượng 0,8) rồi gửi lên địa chỉ do thẻ
//! truyền vào. Chỉ chạy trên trình duyệt; phía server các hàm này không làm gì (giao diện chỉ gọi khi người dùng bấm).
//!
//! Server nhận thân yêu cầu là ảnh JPEG, trả JSON `{"ok": bool, "message": "..."}` (thêm trường khác tùy thẻ).

use std::sync::Arc;

/// Nơi giữ ảnh, file đang chọn. Trình duyệt chỉ có một luồng nên giữ tại chỗ; máy chủ dựng trang trên nhiều luồng (và không
/// bao giờ có ảnh) nên phải dùng kho thường, `new_local` ở đó làm hỏng cả trang (L074).
#[cfg(feature = "hydrate")]
pub type KhoTep = leptos::prelude::LocalStorage;
#[cfg(not(feature = "hydrate"))]
pub type KhoTep = leptos::prelude::SyncStorage;

/// Địa chỉ tạm (`blob:`) để xem trước; trả lại bộ nhớ khi không còn ai giữ ảnh.
struct DiaChiTam(String);

impl Drop for DiaChiTam {
    fn drop(&mut self) {
        #[cfg(feature = "hydrate")]
        let _ = web_sys::Url::revoke_object_url(&self.0);
    }
}

/// Ảnh đã chọn và nén (giữ đối tượng Blob của trình duyệt).
#[derive(Clone)]
pub struct Picked {
    pub name: String,
    preview: Arc<DiaChiTam>,
    #[cfg(feature = "hydrate")]
    blob: web_sys::Blob,
}

impl Picked {
    /// Địa chỉ xem trước (rỗng: file khác, không phải ảnh).
    pub fn xem(&self) -> String {
        self.preview.0.clone()
    }

    /// Dung lượng sau khi nén (byte).
    pub fn dai(&self) -> usize {
        #[cfg(feature = "hydrate")]
        return self.blob.size() as usize;
        #[cfg(not(feature = "hydrate"))]
        0
    }

    /// Địa chỉ xem trước dùng được cả khi đã bỏ `Picked` (tool Chèn ảnh gửi ảnh lên trước, xem sau). Bộ nhớ trả lại khi đóng trang.
    pub fn giu_xem(self) -> String {
        std::mem::forget(self.preview.clone());
        self.xem()
    }
}

/// Cạnh dài tối đa của ảnh gửi đi (px).
pub const CANH: f64 = 1600.0;

/// File giữ nguyên, không nén (PDF, Word…), không có bản xem trước.
pub fn nguyen(a: AnhGoc) -> Picked {
    Picked {
        name: a.ten,
        preview: Arc::new(DiaChiTam(String::new())),
        #[cfg(feature = "hydrate")]
        blob: a.blob,
    }
}

/// Ảnh vẽ lên khung canvas, thu nhỏ còn cạnh dài `canh` px.
#[cfg(feature = "hydrate")]
pub async fn ve(file: &web_sys::Blob, canh: f64) -> Result<web_sys::HtmlCanvasElement, String> {
    ve_khung(file, canh, false).await
}

/// `vuong`: khung vuông, ảnh nằm giữa, chỗ trống là nền trắng.
#[cfg(feature = "hydrate")]
async fn ve_khung(file: &web_sys::Blob, canh: f64, vuong: bool) -> Result<web_sys::HtmlCanvasElement, String> {
    use wasm_bindgen::JsCast;
    use wasm_bindgen_futures::JsFuture;

    let window = web_sys::window().ok_or("Không mở được trình duyệt.")?;
    let bmp: web_sys::ImageBitmap = JsFuture::from(window.create_image_bitmap_with_blob(file).map_err(|_| "Không đọc được ảnh.".to_string())?)
        .await
        .map_err(|_| "không đọc được ảnh (định dạng không hỗ trợ).".to_string())?
        .dyn_into()
        .map_err(|_| "Không đọc được ảnh.".to_string())?;
    let (w, h) = (bmp.width() as f64, bmp.height() as f64);
    let scale = (canh / w.max(h)).min(1.0);
    let (cw, ch) = ((w * scale).round().max(1.0), (h * scale).round().max(1.0));
    let canvas: web_sys::HtmlCanvasElement = window
        .document()
        .ok_or("Không mở được trang.")?
        .create_element("canvas")
        .map_err(|_| "Không xử lý được ảnh.".to_string())?
        .dyn_into()
        .map_err(|_| "Không xử lý được ảnh.".to_string())?;
    let (kw, kh) = if vuong { (cw.max(ch), cw.max(ch)) } else { (cw, ch) };
    canvas.set_width(kw as u32);
    canvas.set_height(kh as u32);
    let ctx: web_sys::CanvasRenderingContext2d = canvas
        .get_context("2d")
        .map_err(|_| "Không xử lý được ảnh.".to_string())?
        .ok_or("Không xử lý được ảnh.")?
        .dyn_into()
        .map_err(|_| "Không xử lý được ảnh.".to_string())?;
    // JPEG không có nền trong suốt: tô trắng trước, không thì ảnh PNG thành nền đen
    ctx.set_fill_style_str("#fff");
    ctx.fill_rect(0.0, 0.0, kw, kh);
    ctx.draw_image_with_image_bitmap_and_dw_and_dh(&bmp, ((kw - cw) / 2.0).floor(), ((kh - ch) / 2.0).floor(), cw, ch).map_err(|_| "Không vẽ được ảnh.".to_string())?;
    bmp.close();
    Ok(canvas)
}

/// Ảnh vừa chọn, thu nhỏ còn cạnh dài `canh` px, dạng PNG viết bằng base64. `vuong` như ở `ve_khung`. `None` = chưa chọn ảnh.
pub async fn chon_png(ev: leptos::ev::Event, canh: f64, vuong: bool) -> Result<Option<String>, String> {
    #[cfg(feature = "hydrate")]
    {
        let input = leptos::prelude::event_target::<web_sys::HtmlInputElement>(&ev);
        let file = input.files().and_then(|l| l.get(0));
        input.set_value("");
        let Some(file) = file else { return Ok(None) };
        let url = ve_khung(&file, canh, vuong).await?.to_data_url().map_err(|_| "Không đọc được ảnh.".to_string())?;
        Ok(url.split_once(',').map(|(_, d)| d.to_string()))
    }
    #[cfg(not(feature = "hydrate"))]
    {
        let _ = (ev, canh, vuong);
        Err("Chỉ chọn được ảnh từ trình duyệt.".to_string())
    }
}

#[cfg(feature = "hydrate")]
async fn compress(file: &web_sys::Blob, canh: f64) -> Result<web_sys::Blob, String> {
    use wasm_bindgen::{closure::Closure, JsCast, JsValue};
    use wasm_bindgen_futures::JsFuture;
    use web_sys::js_sys::Promise;

    let canvas = ve(file, canh).await?;
    let promise = Promise::new(&mut |resolve, _reject| {
        let cb = Closure::once_into_js(move |b: JsValue| {
            let _ = resolve.call1(&JsValue::NULL, &b);
        });
        let _ = canvas.to_blob_with_type_and_encoder_options(cb.unchecked_ref(), "image/jpeg", &JsValue::from_f64(0.8));
    });
    let blob = JsFuture::from(promise).await.map_err(|_| "Không nén được ảnh.".to_string())?;
    blob.dyn_into::<web_sys::Blob>().map_err(|_| "Không nén được ảnh.".to_string())
}

/// Ảnh vừa chọn, chưa nén.
#[cfg(feature = "hydrate")]
pub type Tep = web_sys::File;
#[cfg(not(feature = "hydrate"))]
pub type Tep = ();

#[cfg(feature = "hydrate")]
pub(super) fn tep(ds: Option<web_sys::FileList>) -> Vec<Tep> {
    ds.map(|l| (0..l.length()).filter_map(|i| l.get(i)).collect()).unwrap_or_default()
}

/// Các file vừa chọn ở ô chọn file (dùng trong `on:change`).
pub fn tep_tu_o(ev: &leptos::ev::Event) -> Vec<Tep> {
    #[cfg(feature = "hydrate")]
    {
        let o = leptos::prelude::event_target::<web_sys::HtmlInputElement>(ev);
        let ds = tep(o.files());
        // Cho phép chọn lại đúng ảnh đó lần sau
        o.set_value("");
        ds
    }
    #[cfg(not(feature = "hydrate"))]
    {
        let _ = ev;
        Vec::new()
    }
}

async fn nen(tep: &Tep, canh: f64) -> Result<Picked, String> {
    #[cfg(feature = "hydrate")]
    {
        let name = tep.name();
        let blob = compress(tep, canh).await.map_err(|m| format!("{name}: {m}"))?;
        let dia_chi = web_sys::Url::create_object_url_with_blob(&blob).unwrap_or_default();
        Ok(Picked { name, preview: Arc::new(DiaChiTam(dia_chi)), blob })
    }
    #[cfg(not(feature = "hydrate"))]
    {
        let _ = (tep, canh);
        Err("Chỉ chọn được ảnh từ trình duyệt.".to_string())
    }
}

/// Nén lần lượt tối đa `cho` ảnh; mỗi ảnh xong gọi `xong` một lần (`None` = ảnh hỏng, các ảnh khác vẫn được nhận).
/// Trả về câu báo ảnh hỏng, ảnh quá số (trống = nhận đủ).
pub async fn nen_loat(tep: Vec<Tep>, cho: usize, canh: f64, mut xong: impl FnMut(Option<Picked>)) -> String {
    let du = tep.len().saturating_sub(cho);
    let mut bao = Vec::new();
    for t in tep.iter().take(cho) {
        let kq = nen(t, canh).await;
        if let Err(m) = &kq {
            bao.push(m.clone());
        }
        xong(kq.ok());
    }
    bao.extend(bao_du(cho, du));
    bao.join(" ")
}

fn bao_du(cho: usize, du: usize) -> Option<String> {
    match (cho, du) {
        (_, 0) => None,
        (0, _) => Some("Đã đủ ảnh.".into()),
        _ => Some(format!("Chỉ thêm được {cho} ảnh nữa, còn {du} ảnh chưa lấy.")),
    }
}

/// Chờ `ms` mili giây.
pub async fn cho(ms: i32) {
    #[cfg(feature = "hydrate")]
    {
        let p = web_sys::js_sys::Promise::new(&mut |xong, _| {
            let _ = leptos::prelude::window().set_timeout_with_callback_and_timeout_and_arguments_0(&xong, ms);
        });
        let _ = wasm_bindgen_futures::JsFuture::from(p).await;
    }
    #[cfg(not(feature = "hydrate"))]
    let _ = ms;
}

/// Một ảnh gốc chưa nén: file người dùng chọn, hoặc ảnh tải từ một địa chỉ của app.
#[derive(Clone)]
pub struct AnhGoc {
    pub ten: String,
    #[cfg(feature = "hydrate")]
    blob: web_sys::Blob,
}

/// Gộp dấu tiếng Việt rời (tên file từ iPhone, máy Mac) thành chữ liền để so tên đúng dấu.
#[cfg(feature = "hydrate")]
fn ten_gon(s: &str) -> String {
    js_sys::JsString::from(s).normalize("NFC").into()
}

/// Các file vừa chọn, chưa đọc gì (dùng khi chọn nhiều ảnh, nén từng ảnh để báo tiến độ).
pub fn cac_tep(ev: leptos::ev::Event) -> Vec<AnhGoc> {
    #[cfg(feature = "hydrate")]
    {
        let input = leptos::prelude::event_target::<web_sys::HtmlInputElement>(&ev);
        let ds = input.files().map(|l| (0..l.length()).filter_map(|i| l.get(i)).map(|f| AnhGoc { ten: ten_gon(&f.name()), blob: f.into() }).collect()).unwrap_or_default();
        input.set_value("");
        ds
    }
    #[cfg(not(feature = "hydrate"))]
    {
        let _ = ev;
        vec![]
    }
}

/// Tải một ảnh từ địa chỉ của app.
pub async fn tai_ve(url: &str, ten: String) -> Result<AnhGoc, String> {
    #[cfg(feature = "hydrate")]
    {
        use wasm_bindgen::JsCast;
        use wasm_bindgen_futures::JsFuture;
        const LOI: &str = "Không tải được ảnh.";
        let r: web_sys::Response = JsFuture::from(leptos::prelude::window().fetch_with_str(url)).await.map_err(|_| "Không tải được ảnh. Kiểm tra kết nối mạng.")?.dyn_into().map_err(|_| LOI)?;
        if !r.ok() {
            let chu = JsFuture::from(r.text().map_err(|_| LOI)?).await.ok().and_then(|t| t.as_string()).filter(|t| t.len() < 300 && !t.contains('<'));
            return Err(chu.unwrap_or_else(|| LOI.into()));
        }
        let blob = JsFuture::from(r.blob().map_err(|_| LOI)?).await.map_err(|_| LOI)?.dyn_into().map_err(|_| LOI)?;
        Ok(AnhGoc { ten: ten_gon(&ten), blob })
    }
    #[cfg(not(feature = "hydrate"))]
    {
        let _ = (url, ten);
        Err("Chỉ tải được từ trình duyệt.".to_string())
    }
}

/// Nén một ảnh gốc. Trả về ảnh đã nén và giờ chụp ghi trong ảnh gốc (`gio_chup::doc`).
pub async fn nen_mot(a: &AnhGoc, canh: f64) -> Result<(Picked, Option<String>), String> {
    #[cfg(feature = "hydrate")]
    {
        use wasm_bindgen_futures::JsFuture;
        // Thông tin chụp nằm ở đầu file
        let gio = match a.blob.slice_with_i32_and_i32(0, 256 * 1024) {
            Ok(d) => JsFuture::from(d.array_buffer()).await.ok().and_then(|b| super::gio_chup::doc(&web_sys::js_sys::Uint8Array::new(&b).to_vec())),
            Err(_) => None,
        };
        let blob = compress(&a.blob, canh).await?;
        let dia_chi = web_sys::Url::create_object_url_with_blob(&blob).unwrap_or_default();
        Ok((Picked { name: a.ten.clone(), preview: Arc::new(DiaChiTam(dia_chi)), blob }, gio))
    }
    #[cfg(not(feature = "hydrate"))]
    {
        let _ = (a, canh);
        Err("Chỉ nén được ảnh từ trình duyệt.".to_string())
    }
}

/// Mã hóa một giá trị để ghép vào địa chỉ (`?ma=...`): giữ chữ, số và `-_.~`, còn lại thành `%XX`.
pub fn tham_so(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for b in s.bytes() {
        if b.is_ascii_alphanumeric() || b"-_.~".contains(&b) {
            out.push(b as char);
        } else {
            out.push_str(&format!("%{b:02X}"));
        }
    }
    out
}

/// Câu lỗi khi chưa tới được máy chủ (gửi lại được).
pub const MAT_MANG: &str = "Không gửi được ảnh. Kiểm tra kết nối mạng.";
/// Máy chủ lỗi tạm (mã 5xx: đang khởi động lại, quá tải; gửi lại được).
pub const MAY_CHU_BAN: &str = "Máy chủ đang bận, chưa nhận được ảnh.";

/// Câu lỗi theo mã trả lời; `None` = theo lời nhắn của máy chủ. `chan`: bị chuyển sang trang đăng nhập hoặc trang chọn ứng dụng.
#[cfg_attr(not(feature = "hydrate"), allow(dead_code))]
fn loi_theo_ma(ma: u16, json: bool, chan: bool) -> Option<String> {
    Some(match ma {
        500..=599 => MAY_CHU_BAN.into(),
        _ if json => return None,
        413 => "Ảnh quá lớn.".into(),
        _ if chan || ma == 401 || ma == 403 => "Không có quyền hoặc phiên đăng nhập đã hết hạn. Hãy tải lại trang.".into(),
        _ => format!("Không gửi được ảnh (mã {ma})."),
    })
}

/// Gửi một ảnh tới `url` (`POST`, thân là ảnh). Trả về lời nhắn của server.
#[cfg(feature = "hydrate")]
pub async fn gui(url: &str, p: &Picked) -> Result<String, String> {
    use wasm_bindgen::{JsCast, JsValue};
    use wasm_bindgen_futures::JsFuture;
    use web_sys::js_sys::{self, Reflect};

    let init = web_sys::RequestInit::new();
    init.set_method("POST");
    init.set_body(&p.blob);
    let resp = JsFuture::from(leptos::prelude::window().fetch_with_str_and_init(url, &init)).await.map_err(|_| MAT_MANG.to_string())?;
    let resp: web_sys::Response = resp.dyn_into().map_err(|_| "Phản hồi không hợp lệ.".to_string())?;
    let is_json = resp.headers().get("content-type").ok().flatten().is_some_and(|c| c.contains("json"));
    if let Some(m) = loi_theo_ma(resp.status(), is_json, resp.redirected() && ["/login", "/apps?"].iter().any(|t| resp.url().contains(t))) {
        return Err(m);
    }
    let text = JsFuture::from(resp.text().map_err(|_| "Phản hồi không hợp lệ.".to_string())?).await.map_err(|_| "Phản hồi không hợp lệ.".to_string())?.as_string().unwrap_or_default();
    let parsed = js_sys::JSON::parse(&text).map_err(|_| "Phản hồi không hợp lệ.".to_string())?;
    let get = |k: &str| Reflect::get(&parsed, &JsValue::from_str(k)).ok();
    let ok = get("ok").and_then(|v| v.as_bool()).unwrap_or(false);
    let message = get("message").and_then(|v| v.as_string()).unwrap_or_default();
    if ok { Ok(message) } else { Err(message) }
}

#[cfg(not(feature = "hydrate"))]
pub async fn gui(_url: &str, _p: &Picked) -> Result<String, String> {
    Err("Chỉ gửi được từ trình duyệt.".to_string())
}

#[cfg(test)]
mod tests {
    use super::{bao_du, loi_theo_ma, tham_so, MAY_CHU_BAN};

    #[test]
    fn chon_qua_so_nhan_du_cho_con_lai() {
        assert_eq!(bao_du(4, 0), None);
        assert_eq!(bao_du(3, 2).unwrap(), "Chỉ thêm được 3 ảnh nữa, còn 2 ảnh chưa lấy.");
        assert_eq!(bao_du(0, 1).unwrap(), "Đã đủ ảnh.");
    }

    #[test]
    fn loi_tam_khong_bao_het_phien() {
        for ma in [500, 502, 503, 504] {
            assert_eq!(loi_theo_ma(ma, false, false).unwrap(), MAY_CHU_BAN);
            assert_eq!(loi_theo_ma(ma, true, false).unwrap(), MAY_CHU_BAN);
        }
        let phien = |ma, chan| loi_theo_ma(ma, false, chan).unwrap().contains("phiên đăng nhập");
        assert!(phien(401, false) && phien(403, false) && phien(200, true));
        assert!(!phien(200, false) && !phien(404, false));
        assert_eq!(loi_theo_ma(200, true, false), None);
        assert_eq!(loi_theo_ma(422, true, false), None);
    }

    #[test]
    fn tham_so_ma_hoa_ky_tu_dac_biet() {
        assert_eq!(tham_so("SC-2026-000001"), "SC-2026-000001");
        assert_eq!(tham_so("a b&c/đ"), "a%20b%26c%2F%C4%91");
    }
}

//! Ghi ảnh vào ô của file `.xlsx`, `.xlsm`.
//!
//! Không dựng lại file: chép nguyên từng phần đang có (macro, công thức, định dạng, biểu đồ…), chỉ thêm ảnh và sửa đúng vài
//! chỗ phải khai báo ảnh. Dạng ghi giống hệt dạng Google Sheet lưu khi dùng "Chèn hình ảnh trong ô": `oneCellAnchor` trong
//! một ô, ảnh không lớn hơn ô (`docs/giao-dien/tool-chep-anh.md`). Ảnh vừa ô, giữ tỷ lệ, nằm giữa ô cả ngang lẫn dọc
//! (người dùng chốt 25/12/2026); ô cũng được đặt canh giữa.

use std::collections::{BTreeMap, HashMap, HashSet};
use std::io::{Cursor, Read, Write};
use std::ops::Range;

use quick_xml::events::{BytesStart, Event};
use quick_xml::Reader;
use zip::{write::SimpleFileOptions, CompressionMethod, ZipArchive, ZipWriter};

/// Tổng dung lượng sau giải nén của các phần phải đọc: chặn file nén độc hại làm hết bộ nhớ.
const GIAI_NEN_TOI_DA: u64 = 150 * 1024 * 1024;
const EMU: i64 = 9525;
const HONG: &str = "File Excel hỏng hoặc không đúng định dạng .xlsx, .xlsm. Hãy mở file bằng Excel, lưu lại rồi thử lại.";

/// (dòng, cột) đếm từ 0.
pub type O = (u32, u32);

pub struct Tep<'a> {
    z: ZipArchive<Cursor<&'a [u8]>>,
    dai: usize,
    con: u64,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Trang {
    pub ten: String,
    phan: String,
}

/// Ảnh đang có trong một trang.
#[derive(Clone, Debug, PartialEq)]
pub struct AnhCo {
    pub o: O,
    /// Tên phần chứa ảnh trong file (`xl/media/image1.png`)
    pub phan: String,
    /// Ảnh nằm vắt qua hai dòng: không chắc thuộc dòng nào
    pub vat: bool,
}

pub struct Khung {
    pub gop: Vec<(u32, u32, u32, u32)>,
    pub dong_an: Vec<u32>,
    pub cot_an: Vec<u32>,
}

pub struct Viec<'a> {
    pub o: O,
    pub jpeg: &'a [u8],
}

// ---------------------------------------------------------------- XML

/// Một thẻ mở (hoặc thẻ rỗng) trong XML cùng vị trí byte.
struct The {
    ten: String,
    tt: Vec<(String, String)>,
    /// Vị trí thẻ mở; thẻ rỗng `<a/>` thì `rong`
    vt: Range<usize>,
    rong: bool,
    sau: usize,
}

impl The {
    fn lay(&self, k: &str) -> Option<&str> {
        self.tt.iter().find(|(t, _)| t == k).map(|(_, v)| v.as_str())
    }
    /// Thuộc tính có tiền tố bất kỳ: `r:id` → `id`
    fn lay_co_tien_to(&self, k: &str) -> Option<&str> {
        self.tt.iter().find(|(t, _)| t.split_once(':').is_some_and(|(_, d)| d == k)).map(|(_, v)| v.as_str())
    }
    fn so<T: std::str::FromStr>(&self, k: &str) -> Option<T> {
        self.lay(k)?.trim().parse().ok()
    }
}

/// Tên không có tiền tố.
fn ten_goc(t: &str) -> &str {
    t.rsplit(':').next().unwrap_or(t)
}

fn doc_the(e: &BytesStart, vt: Range<usize>, rong: bool, sau: usize) -> Result<The, String> {
    let mut tt = Vec::new();
    for a in e.attributes().with_checks(false) {
        let a = a.map_err(|_| HONG)?;
        tt.push((a.key.as_ref().to_string(), quick_xml::escape::unescape(&a.value).map_err(|_| HONG)?.into_owned()));
    }
    Ok(The { ten: e.name().as_ref().to_string(), tt, vt, rong, sau })
}

enum Su<'a> {
    Mo(&'a The),
    /// Thẻ đóng: tên, vị trí, độ sâu của thẻ đó
    Dong(&'a str, Range<usize>, usize),
    Chu(&'a str),
}

/// Đi qua từng thẻ. `sau` = độ sâu, thẻ gốc là 0. Thẻ rỗng chỉ gọi `Mo`.
fn duyet(xml: &[u8], mut f: impl FnMut(Su) -> Result<(), String>) -> Result<(), String> {
    let mut r = Reader::from_reader(xml);
    r.config_mut().check_end_names = true;
    let (mut sau, mut truoc) = (0usize, 0usize);
    loop {
        let e = r.read_event().map_err(|_| HONG)?;
        let nay = r.buffer_position() as usize;
        match e {
            Event::Start(s) => {
                f(Su::Mo(&doc_the(&s, truoc..nay, false, sau)?))?;
                sau += 1;
            }
            Event::Empty(s) => f(Su::Mo(&doc_the(&s, truoc..nay, true, sau)?))?,
            Event::End(s) => {
                sau = sau.checked_sub(1).ok_or(HONG)?;
                f(Su::Dong(s.name().as_ref(), truoc..nay, sau))?;
            }
            Event::Text(t) => f(Su::Chu(&t))?,
            Event::Eof => return if sau == 0 { Ok(()) } else { Err(HONG.into()) },
            _ => {}
        }
        truoc = nay;
    }
}

fn thoat(s: &str) -> String {
    s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;")
}

/// Các chỗ sửa trong một phần: thay đoạn `vt` bằng `moi` (đoạn rỗng = chèn). Không được chồng nhau.
#[derive(Default)]
struct Sua(Vec<(Range<usize>, String)>);

impl Sua {
    fn chen(&mut self, tai: usize, moi: String) {
        self.0.push((tai..tai, moi));
    }
    fn ap(mut self, xml: &[u8]) -> Vec<u8> {
        self.0.sort_by_key(|(v, _)| v.start);
        let mut ra = Vec::with_capacity(xml.len() + self.0.iter().map(|s| s.1.len()).sum::<usize>());
        let mut den = 0;
        for (v, moi) in self.0 {
            ra.extend_from_slice(&xml[den..v.start]);
            ra.extend_from_slice(moi.as_bytes());
            den = v.end;
        }
        ra.extend_from_slice(&xml[den..]);
        ra
    }
}

/// Thêm `dau` ngay sau thẻ mở gốc và `cuoi` ngay trước thẻ đóng gốc.
fn them_vao_goc(xml: &[u8], dau: &str, cuoi: &str) -> Result<Vec<u8>, String> {
    let mut s = Sua::default();
    duyet(xml, |e| {
        match e {
            Su::Mo(t) if t.sau == 0 && t.rong => {
                let mo = std::str::from_utf8(&xml[t.vt.clone()]).map_err(|_| HONG)?;
                let mo = mo.trim_end_matches('>').trim_end_matches('/').trim_end();
                s.0.push((t.vt.clone(), format!("{mo}>{dau}{cuoi}</{}>", t.ten)));
            }
            Su::Mo(t) if t.sau == 0 => s.chen(t.vt.end, dau.into()),
            Su::Dong(_, vt, 0) => s.chen(vt.start, cuoi.into()),
            _ => {}
        }
        Ok(())
    })?;
    if s.0.is_empty() {
        return Err(HONG.into());
    }
    Ok(s.ap(xml))
}

// ---------------------------------------------------------------- gói file

#[derive(Clone)]
struct QuanHe {
    id: String,
    loai: String,
    /// Đường dẫn trong gói; `None` = liên kết ra ngoài
    dich: Option<String>,
    /// Địa chỉ của liên kết ra ngoài
    ngoai: Option<String>,
}

fn tep_quan_he(phan: &str) -> String {
    match phan.rsplit_once('/') {
        Some((d, t)) => format!("{d}/_rels/{t}.rels"),
        None => format!("_rels/{phan}.rels"),
    }
}

/// Đường dẫn trong gói của `dich` viết trong quan hệ của `phan`.
fn noi(phan: &str, dich: &str) -> String {
    let mut p: Vec<&str> = if dich.starts_with('/') { vec![] } else { phan.split('/').collect() };
    p.pop();
    for d in dich.split('/') {
        match d {
            "" | "." => {}
            ".." => {
                p.pop();
            }
            d => p.push(d),
        }
    }
    p.join("/")
}

/// Đường dẫn tương đối từ `phan` tới `dich`.
fn tuong_doi(phan: &str, dich: &str) -> String {
    let (a, b): (Vec<&str>, Vec<&str>) = (phan.split('/').collect(), dich.split('/').collect());
    let chung = a[..a.len() - 1].iter().zip(&b[..b.len() - 1]).take_while(|(x, y)| x == y).count();
    let mut ra = vec![".."; a.len() - 1 - chung];
    ra.extend(&b[chung..]);
    ra.join("/")
}

impl<'a> Tep<'a> {
    pub fn mo(b: &'a [u8]) -> Result<Self, String> {
        // File Excel có mật khẩu là một dạng khác hẳn (OLE), cùng đầu file với .xls đời cũ
        if b.starts_with(&[0xD0, 0xCF, 0x11, 0xE0]) {
            return Err("File có mật khẩu hoặc là .xls đời cũ. Hãy lưu thành .xlsx, .xlsm không mật khẩu.".into());
        }
        let z = ZipArchive::new(Cursor::new(b)).map_err(|_| HONG)?;
        let t = Tep { z, dai: b.len(), con: GIAI_NEN_TOI_DA };
        if t.co("mimetype") || !t.co("[Content_Types].xml") {
            return Err("Chỉ nhận file Excel .xlsx, .xlsm.".into());
        }
        Ok(t)
    }

    fn co(&self, phan: &str) -> bool {
        self.z.index_for_name(phan).is_some()
    }

    pub fn doc(&mut self, phan: &str) -> Result<Vec<u8>, String> {
        let f = self.z.by_name(phan).map_err(|_| HONG)?;
        let mut ra = Vec::new();
        // Đếm số byte đọc được thật, không tin số ghi trong file
        f.take(self.con + 1).read_to_end(&mut ra).map_err(|_| HONG)?;
        self.con = self.con.checked_sub(ra.len() as u64).ok_or("File quá lớn sau khi giải nén.")?;
        Ok(ra)
    }

    /// Phần XML. Bản UTF-16 (hiếm) thì đổi sang UTF-8.
    fn xml(&mut self, phan: &str) -> Result<Vec<u8>, String> {
        let b = self.doc(phan)?;
        let nho = match b {
            // Dấu đầu file UTF-8: bộ đọc XML bỏ qua nên vị trí byte sẽ lệch
            _ if b.starts_with(&[0xEF, 0xBB, 0xBF]) => return Ok(b[3..].to_vec()),
            _ if b.starts_with(&[0xFF, 0xFE]) => true,
            _ if b.starts_with(&[0xFE, 0xFF]) => false,
            _ => return Ok(b),
        };
        let u: Vec<u16> = b[2..].chunks_exact(2).map(|c| if nho { u16::from_le_bytes([c[0], c[1]]) } else { u16::from_be_bytes([c[0], c[1]]) }).collect();
        Ok(String::from_utf16(&u).map_err(|_| HONG)?.replacen("UTF-16", "UTF-8", 1).replacen("utf-16", "utf-8", 1).into_bytes())
    }

    fn quan_he(&mut self, phan: &str) -> Result<Vec<QuanHe>, String> {
        let tep = tep_quan_he(phan);
        if !self.co(&tep) {
            return Ok(vec![]);
        }
        let xml = self.xml(&tep)?;
        let mut ra = Vec::new();
        duyet(&xml, |e| {
            if let Su::Mo(t) = e {
                if ten_goc(&t.ten) == "Relationship" {
                    let ngoai = t.lay("TargetMode") == Some("External");
                    ra.push(QuanHe {
                        id: t.lay("Id").unwrap_or_default().into(),
                        loai: t.lay("Type").unwrap_or_default().into(),
                        dich: t.lay("Target").filter(|_| !ngoai).map(|d| noi(phan, d)),
                        ngoai: t.lay("Target").filter(|_| ngoai).map(String::from),
                    });
                }
            }
            Ok(())
        })?;
        Ok(ra)
    }

    fn phan_cua_so(&mut self, duoi: &str) -> Result<Option<String>, String> {
        let wb = self.so_tinh()?;
        Ok(self.quan_he(&wb)?.into_iter().find(|q| q.loai.ends_with(duoi)).and_then(|q| q.dich).filter(|p| self.co(p)))
    }

    fn chi_tiet(&mut self, xml: &[u8], can: &HashSet<u32>) -> Result<ChiTiet, String> {
        let mut ct = doc_trang(xml, can)?;
        if let Some(p) = self.phan_cua_so("/styles")? {
            ct.chu_so = chu_so(&self.xml(&p)?)?;
        }
        Ok(ct)
    }

    fn so_tinh(&mut self) -> Result<String, String> {
        self.quan_he("")?.into_iter().find(|q| q.loai.ends_with("/officeDocument")).and_then(|q| q.dich).filter(|p| self.co(p)).ok_or(HONG.into())
    }

    /// Các trang tính theo thứ tự trong file (bỏ trang chỉ có biểu đồ).
    pub fn cac_trang(&mut self) -> Result<Vec<Trang>, String> {
        let wb = self.so_tinh()?;
        let qh = self.quan_he(&wb)?;
        let xml = self.xml(&wb)?;
        let mut ra = Vec::new();
        duyet(&xml, |e| {
            if let Su::Mo(t) = e {
                if ten_goc(&t.ten) == "sheet" && t.sau == 2 {
                    let q = qh.iter().find(|q| Some(q.id.as_str()) == t.lay_co_tien_to("id") && q.loai.ends_with("/worksheet"));
                    if let (Some(ten), Some(phan)) = (t.lay("name"), q.and_then(|q| q.dich.clone())) {
                        ra.push(Trang { ten: ten.into(), phan });
                    }
                }
            }
            Ok(())
        })?;
        ra.retain(|t| self.co(&t.phan));
        if ra.is_empty() {
            return Err("File không có trang tính nào.".into());
        }
        Ok(ra)
    }

    pub fn trang(&mut self, ten: &str) -> Result<Trang, String> {
        self.cac_trang()?.into_iter().find(|t| t.ten == ten).ok_or_else(|| format!("Không thấy trang \"{ten}\" trong file."))
    }

    /// Địa chỉ gắn vào ô (Chèn liên kết). Gắn cho cả vùng thì tính ô đầu.
    pub fn lien_ket(&mut self, t: &Trang) -> Result<Vec<(O, String)>, String> {
        let qh = self.quan_he(&t.phan)?;
        let mut ra = Vec::new();
        duyet(&self.xml(&t.phan)?, |e| {
            if let Su::Mo(h) = e {
                if ten_goc(&h.ten) == "hyperlink" {
                    let o = h.lay("ref").and_then(|r| doc_o(r.split(':').next()?));
                    let l = qh.iter().find(|q| Some(q.id.as_str()) == h.lay_co_tien_to("id")).and_then(|q| q.ngoai.clone());
                    ra.extend(o.zip(l));
                }
            }
            Ok(())
        })?;
        Ok(ra)
    }

    /// Ô gộp, dòng ẩn, cột ẩn (trong `so_cot` cột đầu).
    pub fn khung(&mut self, t: &Trang, so_cot: u32) -> Result<Khung, String> {
        let ct = doc_trang(&self.xml(&t.phan)?, &HashSet::new())?;
        let khong = HashMap::new();
        Ok(Khung {
            gop: ct.gop.iter().map(|(a, b)| (a.0, a.1, b.0, b.1)).collect(),
            dong_an: ct.dong.iter().map(|d| d.r).filter(|d| ct.cao_px(*d, &khong) < 1.0).collect(),
            cot_an: (0..so_cot).filter(|c| ct.rong_cot(*c) < 1.0).collect(),
        })
    }

    /// Ô thật của từng ô (ô gộp thì về ô góc) và ô đó có đang ẩn không.
    pub fn xem_o(&mut self, t: &Trang, o: &[O]) -> Result<Vec<(O, bool)>, String> {
        let xml = self.xml(&t.phan)?;
        let ct = self.chi_tiet(&xml, &HashSet::new())?;
        Ok(o.iter()
            .map(|o| {
                let o = o_that(&ct.gop, *o);
                let (c, d) = ct.co_o(o, &HashMap::new());
                (o, c.iter().sum::<f64>() < 1.0 || d.iter().sum::<f64>() < 1.0)
            })
            .collect())
    }

    /// Ảnh đang nằm ở các ô của trang: ảnh đặt lên ô (cũng là dạng Google lưu ảnh trong ô) và ảnh "Place in Cell" của Excel.
    pub fn anh_co(&mut self, t: &Trang) -> Result<Vec<AnhCo>, String> {
        let xml = self.xml(&t.phan)?;
        let ct = self.chi_tiet(&xml, &HashSet::new())?;
        let qh = self.quan_he(&t.phan)?;
        let mut ra = Vec::new();
        if let Some(ve) = ct.ve.as_ref().and_then(|id| qh.iter().find(|q| q.id == *id)).and_then(|q| q.dich.clone()).filter(|p| self.co(p)) {
            let qv = self.quan_he(&ve)?;
            for n in doc_ve(&self.xml(&ve)?)?.neo {
                for a in &n.anh {
                    if let Some(phan) = qv.iter().find(|q| q.id == *a).and_then(|q| q.dich.clone()).filter(|p| self.co(p)) {
                        ra.push(AnhCo { o: ct.o_cua(&n), phan, vat: ct.vat_dong(&n) });
                    }
                }
            }
        }
        if !ct.vm.is_empty() {
            let gia_tri = self.anh_place_in_cell()?;
            ra.extend(ct.vm.iter().filter_map(|(o, vm)| Some(AnhCo { o: *o, phan: gia_tri.get(vm)?.clone(), vat: false })));
        }
        ra.sort_by(|a, b| (a.o, &a.phan).cmp(&(b.o, &b.phan)));
        Ok(ra)
    }

    /// Số `vm` của ô → phần chứa ảnh, theo chuỗi khai báo của Excel: metadata → rdrichvalue → richValueRel → ảnh.
    fn anh_place_in_cell(&mut self) -> Result<HashMap<u32, String>, String> {
        let wb = self.so_tinh()?;
        let qh = self.quan_he(&wb)?;
        let tim = |s: &Self, d: &str| qh.iter().find(|q| q.loai.ends_with(d)).and_then(|q| q.dich.clone()).filter(|p| s.co(p));
        let (Some(meta), Some(gt), Some(ct), Some(rel)) = (tim(self, "/sheetMetadata"), tim(self, "/rdRichValue"), tim(self, "/rdRichValueStructure"), tim(self, "/richValueRel")) else {
            return Ok(HashMap::new());
        };
        // metadata: danh sách loại, `rvb` theo thứ tự trong XLRICHVALUE, `rc` theo thứ tự trong valueMetadata
        let (mut loai, mut rvb, mut rc): (Vec<String>, Vec<usize>, Vec<Option<(usize, usize)>>) = Default::default();
        let mut trong = String::new();
        duyet(&self.xml(&meta)?, |e| {
            if let Su::Mo(t) = e {
                let ten = ten_goc(&t.ten);
                if t.sau == 1 {
                    trong = if ten == "futureMetadata" { t.lay("name").unwrap_or_default().into() } else { ten.into() };
                }
                match (trong.as_str(), ten) {
                    (_, "metadataType") => loai.push(t.lay("name").unwrap_or_default().into()),
                    ("XLRICHVALUE", "rvb") => rvb.push(t.so("i").unwrap_or(usize::MAX)),
                    ("valueMetadata", "bk") => rc.push(None),
                    ("valueMetadata", "rc") => {
                        if let (Some(c), Some(l), Some(v)) = (rc.last_mut(), t.so("t"), t.so("v")) {
                            *c = Some((l, v));
                        }
                    }
                    _ => {}
                }
            }
            Ok(())
        })?;
        // Cấu trúc nào là ảnh, số thứ tự ảnh nằm ở khóa thứ mấy
        let mut ctr: Vec<Option<usize>> = Vec::new();
        let mut k = 0;
        duyet(&self.xml(&ct)?, |e| {
            if let Su::Mo(t) = e {
                match ten_goc(&t.ten) {
                    "s" => {
                        ctr.push(None);
                        k = 0;
                    }
                    "k" => {
                        if t.lay("n") == Some("_rvRel:LocalImageIdentifier") {
                            if let Some(c) = ctr.last_mut() {
                                *c = Some(k);
                            }
                        }
                        k += 1;
                    }
                    _ => {}
                }
            }
            Ok(())
        })?;
        let mut rv: Vec<(usize, Vec<String>)> = Vec::new();
        let mut dang_v = false;
        duyet(&self.xml(&gt)?, |e| {
            match e {
                Su::Mo(t) => {
                    dang_v = false;
                    match ten_goc(&t.ten) {
                        "rv" => rv.push((t.so("s").unwrap_or(usize::MAX), vec![])),
                        "v" => {
                            if let Some(r) = rv.last_mut() {
                                r.1.push(String::new());
                                dang_v = !t.rong;
                            }
                        }
                        _ => {}
                    }
                }
                Su::Chu(c) if dang_v => {
                    if let Some(v) = rv.last_mut().and_then(|r| r.1.last_mut()) {
                        v.push_str(c);
                    }
                }
                Su::Dong(..) => dang_v = false,
                _ => {}
            }
            Ok(())
        })?;
        let mut ids = Vec::new();
        duyet(&self.xml(&rel)?, |e| {
            if let Su::Mo(t) = e {
                if ten_goc(&t.ten) == "rel" {
                    ids.push(t.lay_co_tien_to("id").unwrap_or_default().to_string());
                }
            }
            Ok(())
        })?;
        let qr = self.quan_he(&rel)?;
        let mot = |r: &Option<(usize, usize)>| -> Option<String> {
            let (l, v) = (*r)?;
            loai.get(l.checked_sub(1)?).filter(|t| *t == "XLRICHVALUE")?;
            let (s, gt) = rv.get(*rvb.get(v)?)?;
            let i: usize = gt.get((*ctr.get(*s)?)?)?.trim().parse().ok()?;
            let id = ids.get(i)?;
            qr.iter().find(|q| q.id == *id)?.dich.clone().filter(|p| self.co(p))
        };
        Ok(rc.iter().enumerate().filter_map(|(i, r)| Some((i as u32 + 1, mot(r)?))).collect())
    }
}

// ---------------------------------------------------------------- trang tính, bản vẽ

struct DongXml {
    r: u32,
    vt: Range<usize>,
    rong: bool,
    /// Chỗ trước thẻ đóng `</row>`
    cuoi: usize,
    kieu: Option<u32>,
    /// Các ô, chỉ giữ của dòng cần sửa
    o: Vec<OXml>,
    cao: Option<f64>,
    an: bool,
}

struct OXml {
    cot: u32,
    vt: Range<usize>,
    kieu: Option<u32>,
}

struct Cot {
    tu: u32,
    den: u32,
    rong: f64,
    an: bool,
    kieu: Option<u32>,
}

struct ChiTiet {
    /// Tiền tố của thẻ gốc ("" hoặc "x:")
    tien_to: String,
    /// Bản "Strict Open XML" dùng bộ tên khác
    strict: bool,
    cot: Vec<Cot>,
    /// Bề ngang một chữ số của phông mặc định (px)
    chu_so: f64,
    rong_md: f64,
    cao_md: f64,
    dong: Vec<DongXml>,
    /// Dòng → vị trí trong `dong`
    tra: HashMap<u32, usize>,
    /// `<sheetData>`: vị trí thẻ mở, có rỗng không, chỗ trước thẻ đóng
    du_lieu: Option<(Range<usize>, bool, usize)>,
    gop: Vec<(O, O)>,
    ve: Option<String>,
    /// Chỗ được phép đặt `<drawing>`
    cho_ve: usize,
    vm: Vec<(O, u32)>,
}

/// Các thẻ phải đứng sau `<drawing>` theo thứ tự của định dạng.
const SAU_VE: [&str; 12] = ["drawing", "legacyDrawing", "legacyDrawingHF", "drawingHF", "picture", "oleObjects", "controls", "webPublishItems", "tableParts", "extLst", "AlternateContent", "legacyDrawingHeaderFooter"];

/// "C5" → (4, 2).
pub fn doc_o(s: &str) -> Option<O> {
    let s = s.replace('$', "");
    let i = s.find(|c: char| c.is_ascii_digit())?;
    let (c, d) = s.split_at(i);
    if c.is_empty() || c.len() > 3 {
        return None;
    }
    let cot = c.bytes().try_fold(0u32, |t, b| b.is_ascii_alphabetic().then(|| t * 26 + (b.to_ascii_uppercase() - b'A') as u32 + 1))?;
    let dong: u32 = d.parse().ok()?;
    (dong >= 1 && dong <= 1_048_576 && cot <= 16_384).then(|| (dong - 1, cot - 1))
}

fn doc_trang(xml: &[u8], can: &HashSet<u32>) -> Result<ChiTiet, String> {
    let mut c = ChiTiet { tien_to: String::new(), strict: false, cot: vec![], chu_so: 7.0, rong_md: 0.0, cao_md: 15.0, dong: vec![], tra: HashMap::new(), du_lieu: None, gop: vec![], ve: None, cho_ve: 0, vm: vec![] };
    let (mut dong, mut cot, mut goc) = (0u32, 0u32, String::new());
    let mut co_goc = false;
    duyet(xml, |e| {
        match e {
            Su::Mo(t) if t.sau == 0 => {
                co_goc = ten_goc(&t.ten) == "worksheet" && !t.rong;
                goc = t.ten.clone();
                c.tien_to = t.ten.strip_suffix("worksheet").unwrap_or_default().into();
                c.strict = t.tt.iter().any(|(k, v)| k.starts_with("xmlns") && v == "http://purl.oclc.org/ooxml/spreadsheetml/main");
            }
            Su::Mo(t) => {
                let ten = ten_goc(&t.ten);
                if t.sau == 1 && c.du_lieu.is_some() && c.cho_ve == 0 && SAU_VE.contains(&ten) {
                    c.cho_ve = t.vt.start;
                }
                match (t.sau, ten) {
                    (1, "sheetFormatPr") => {
                        let co_so = t.so::<f64>("baseColWidth").unwrap_or(8.0);
                        c.rong_md = t.so("defaultColWidth").unwrap_or(co_so + 0.71);
                        c.cao_md = t.so("defaultRowHeight").unwrap_or(15.0);
                    }
                    (2, "col") => {
                        if let (Some(a), Some(b)) = (t.so::<u32>("min"), t.so::<u32>("max")) {
                            let an = matches!(t.lay("hidden"), Some("1" | "true"));
                            c.cot.push(Cot { tu: a.saturating_sub(1), den: b.saturating_sub(1), rong: t.so("width").unwrap_or(0.0), an, kieu: t.so("style") });
                        }
                    }
                    (1, "sheetData") => c.du_lieu = Some((t.vt.clone(), t.rong, t.vt.end)),
                    (2, "row") => {
                        dong = t.so::<u32>("r").filter(|r| *r > 0).unwrap_or(dong + 1);
                        cot = 0;
                        c.tra.insert(dong - 1, c.dong.len());
                        c.dong.push(DongXml { r: dong - 1, vt: t.vt.clone(), rong: t.rong, cuoi: t.vt.end, kieu: t.so("s"), o: vec![], cao: t.so("ht"), an: matches!(t.lay("hidden"), Some("1" | "true")) });
                    }
                    (3, "c") => {
                        let o = t.lay("r").and_then(doc_o).unwrap_or((dong.saturating_sub(1), cot));
                        cot = o.1 + 1;
                        if let Some(d) = c.dong.last_mut().filter(|d| can.contains(&d.r)) {
                            d.o.push(OXml { cot: o.1, vt: t.vt.clone(), kieu: t.so("s") });
                        }
                        if let Some(vm) = t.so("vm") {
                            c.vm.push((o, vm));
                        }
                    }
                    (2, "mergeCell") => {
                        if let Some((a, b)) = t.lay("ref").and_then(|r| r.split_once(':')).and_then(|(a, b)| Some((doc_o(a)?, doc_o(b)?))) {
                            c.gop.push((a, b));
                        }
                    }
                    (1, "drawing") => c.ve = t.lay_co_tien_to("id").map(String::from),
                    _ => {}
                }
            }
            Su::Dong(ten, vt, sau) => {
                if sau == 1 && ten_goc(ten) == "sheetData" {
                    if let Some(d) = c.du_lieu.as_mut() {
                        d.2 = vt.start;
                    }
                }
                if sau == 2 && ten_goc(ten) == "row" {
                    if let Some(d) = c.dong.last_mut() {
                        d.cuoi = vt.start;
                    }
                }
                if sau == 0 && ten == goc && c.cho_ve == 0 {
                    c.cho_ve = vt.start;
                }
            }
            Su::Chu(_) => {}
        }
        Ok(())
    })?;
    if !co_goc || c.du_lieu.is_none() {
        return Err(HONG.into());
    }
    if c.rong_md <= 0.0 {
        c.rong_md = 8.71;
    }
    Ok(c)
}

/// Ô thật của `o`: ô gộp thì là ô góc trên trái.
pub fn o_that(gop: &[(O, O)], o: O) -> O {
    gop.iter().find(|(a, b)| (a.0..=b.0).contains(&o.0) && (a.1..=b.1).contains(&o.1)).map_or(o, |g| g.0)
}

impl ChiTiet {
    fn dong_o(&self, d: u32) -> Option<&DongXml> {
        self.dong.get(*self.tra.get(&d)?)
    }

    /// Chiều cao dòng (pt), kể cả khi đang ẩn.
    fn cao_dong(&self, d: u32) -> f64 {
        self.dong_o(d).and_then(|x| x.cao).unwrap_or(self.cao_md)
    }

    /// Bề ngang cột (px); ẩn = 0.
    fn rong_cot(&self, c: u32) -> f64 {
        match self.cot.iter().find(|x| (x.tu..=x.den).contains(&c)) {
            Some(x) if x.an => 0.0,
            Some(x) if x.rong > 0.0 => (x.rong * self.chu_so).round(),
            _ => (self.rong_md * self.chu_so).round(),
        }
    }

    /// Chiều cao dòng (px); ẩn = 0. `cao` = dòng sẽ được đặt chiều cao mới (pt).
    fn cao_px(&self, d: u32, cao: &HashMap<u32, f64>) -> f64 {
        if self.dong_o(d).is_some_and(|x| x.an) {
            return 0.0;
        }
        (cao.get(&d).copied().unwrap_or_else(|| self.cao_dong(d)) * 4.0 / 3.0).round()
    }

    /// Bề ngang từng cột, chiều cao từng dòng của ô (tính cả phần gộp).
    fn co_o(&self, o: O, cao: &HashMap<u32, f64>) -> (Vec<f64>, Vec<f64>) {
        let (a, b) = self.gop.iter().find(|g| g.0 == o).copied().unwrap_or((o, o));
        // Gộp cả cột, cả trang: không cần cộng hết
        ((a.1..=b.1.min(a.1 + 200)).map(|c| self.rong_cot(c)).collect(), (a.0..=b.0.min(a.0 + 2000)).map(|d| self.cao_px(d, cao)).collect())
    }

    /// Ảnh bắt đầu giữa một dòng và lấn sang dòng khác gần bằng hoặc hơn dòng của nó (`o_cua`): không biết chắc là ảnh của dòng nào.
    fn vat_dong(&self, n: &Neo) -> bool {
        let khong = HashMap::new();
        let cao = |d: u32| self.cao_px(d, &khong);
        let (tu, lech) = (n.o.0, n.lech.0 as f64 / EMU as f64);
        let dai = match (n.co, n.den) {
            (Some(c), _) => c.0 as f64 / EMU as f64,
            (_, Some(((d, l), _))) if d >= tu => (tu..d.min(tu + 500)).map(cao).sum::<f64>() + l as f64 / EMU as f64 - lech,
            _ => return false,
        };
        if lech <= 0.1 * cao(tu) {
            return false;
        }
        // Phần ảnh nằm trong từng dòng; dòng của cùng một ô gộp tính chung
        let mut phu: BTreeMap<u32, f64> = BTreeMap::new();
        let (mut d, mut tren) = (tu, -lech);
        while tren < dai && d < tu + 500 {
            let duoi = tren + cao(d);
            *phu.entry(o_that(&self.gop, (d, n.o.1)).0).or_default() += duoi.min(dai) - tren.max(0.0);
            (tren, d) = (duoi, d + 1);
        }
        let cua = self.o_cua(n).0;
        let nay = phu.get(&cua).copied().unwrap_or(0.0);
        phu.iter().any(|(k, v)| *k != cua && *v >= 0.7 * nay)
    }

    /// Ô của một ảnh: ô chứa góc trên trái, trừ khi ảnh chỉ lấn vào ô đó một chút thì là ô kế bên.
    fn o_cua(&self, n: &Neo) -> O {
        let mot = |tu: u32, lech: i64, dai: Option<f64>, co: &dyn Fn(u32) -> f64| {
            let (c, lech) = (co(tu), lech as f64 / EMU as f64);
            let ke = co(tu + 1);
            match dai {
                Some(d) if c - lech < 0.3 * d.min(ke) => tu + 1,
                _ => tu,
            }
        };
        let khong = HashMap::new();
        let (ngang, doc): (Box<dyn Fn(u32) -> f64>, Box<dyn Fn(u32) -> f64>) = (Box::new(|c| self.rong_cot(c)), Box::new(|d| self.cao_px(d, &khong)));
        let dai = |tu: (u32, i64), ext: Option<i64>, den: Option<(u32, i64)>, co: &dyn Fn(u32) -> f64| match (ext, den) {
            (Some(e), _) => Some(e as f64 / EMU as f64),
            (_, Some(d)) if d.0 >= tu.0 => Some((tu.0..d.0.min(tu.0 + 500)).map(co).sum::<f64>() + (d.1 - tu.1) as f64 / EMU as f64),
            _ => None,
        };
        let o = (mot(n.o.0, n.lech.0, dai((n.o.0, n.lech.0), n.co.map(|c| c.0), n.den.map(|d| d.0), &*doc), &*doc), mot(n.o.1, n.lech.1, dai((n.o.1, n.lech.1), n.co.map(|c| c.1), n.den.map(|d| d.1), &*ngang), &*ngang));
        o_that(&self.gop, o)
    }
}

/// Bề ngang một chữ số (px) của phông mặc định: đơn vị đo bề ngang cột trong file Excel.
/// Đối chiếu ảnh chụp màn hình Google Sheet 25/12/2026: Calibri 11, cột 26,71 rộng 187 px.
fn chu_so(styles: &[u8]) -> Result<f64, String> {
    let (mut ten, mut co, mut xong) = (String::new(), 11.0f64, false);
    let mut trong = false;
    duyet(styles, |e| {
        match e {
            Su::Mo(t) if !xong => match (t.sau, ten_goc(&t.ten)) {
                (1, x) => trong = x == "fonts",
                (3, "name") if trong => ten = t.lay("val").unwrap_or_default().to_lowercase(),
                (3, "sz") if trong => co = t.so("val").unwrap_or(11.0),
                _ => {}
            },
            Su::Dong(x, _, 2) if trong && ten_goc(x) == "font" => xong = true,
            _ => {}
        }
        Ok(())
    })?;
    let ty = match ten.as_str() {
        "arial" | "helvetica" | "liberation sans" | "tahoma" | "roboto" => 0.55,
        "times new roman" | "cambria" => 0.5,
        "verdana" => 0.636,
        _ => 0.507,
    };
    Ok((ty * co * 4.0 / 3.0).round().clamp(5.0, 20.0))
}

struct Neo {
    o: O,
    /// Lệch so với góc ô: (dọc, ngang), EMU
    lech: (i64, i64),
    /// (cao, ngang), EMU
    co: Option<(i64, i64)>,
    /// Điểm cuối của `twoCellAnchor`: ((dòng, lệch), (cột, lệch))
    den: Option<((u32, i64), (u32, i64))>,
    anh: Vec<String>,
    /// Chỉ là một ảnh (không phải nhóm hình, biểu đồ): thay được
    thay_duoc: bool,
    vt: Range<usize>,
}

struct Ve {
    neo: Vec<Neo>,
    id_lon: u32,
}

/// Các ảnh trong bản vẽ và ô chứa góc trên trái của chúng.
fn doc_ve(xml: &[u8]) -> Result<Ve, String> {
    let mut v = Ve { neo: vec![], id_lon: 0 };
    // (độ sâu, ảnh chờ thêm)
    let mut mo: Option<usize> = None;
    // `trong`: 1 = <from>, 2 = <to>; `truong`: 1 cột, 2 dòng, 3 lệch ngang, 4 lệch dọc
    let (mut trong, mut truong) = (0u8, 0u8);
    duyet(xml, |e| {
        match e {
            Su::Mo(t) => {
                truong = 0;
                match ten_goc(&t.ten) {
                    "oneCellAnchor" | "twoCellAnchor" if mo.is_none() => {
                        mo = Some(t.sau);
                        v.neo.push(Neo { o: (0, 0), lech: (0, 0), co: None, den: None, anh: vec![], thay_duoc: t.sau == 1, vt: t.vt.clone() });
                    }
                    "cNvPr" => v.id_lon = v.id_lon.max(t.so("id").unwrap_or(0)),
                    "from" if mo.is_some() => trong = 1,
                    "to" if mo.is_some() => {
                        trong = 2;
                        if let Some(n) = v.neo.last_mut() {
                            n.den = Some(((0, 0), (0, 0)));
                        }
                    }
                    "col" if trong > 0 => truong = 1,
                    "row" if trong > 0 => truong = 2,
                    "colOff" if trong > 0 => truong = 3,
                    "rowOff" if trong > 0 => truong = 4,
                    "ext" if mo.is_some_and(|m| m + 1 == t.sau) => {
                        if let (Some(n), Some(cx), Some(cy)) = (v.neo.last_mut(), t.so("cx"), t.so("cy")) {
                            n.co = Some((cy, cx));
                        }
                    }
                    ten => {
                        if let (Some(_), Some(n)) = (mo, v.neo.last_mut()) {
                            match ten {
                                "blip" => n.anh.extend(t.lay_co_tien_to("embed").map(String::from)),
                                "grpSp" | "graphicFrame" | "sp" | "cxnSp" => n.thay_duoc = false,
                                _ => {}
                            }
                        }
                    }
                }
            }
            Su::Chu(c) => {
                if let (Some(n), Ok(s)) = (v.neo.last_mut().filter(|_| truong > 0), c.trim().parse::<i64>()) {
                    let k = s.max(0) as u32;
                    match (trong, truong, n.den.as_mut()) {
                        (1, 1, _) => n.o.1 = k,
                        (1, 2, _) => n.o.0 = k,
                        (1, 3, _) => n.lech.1 = s,
                        (1, 4, _) => n.lech.0 = s,
                        (2, 1, Some(d)) => d.1 .0 = k,
                        (2, 2, Some(d)) => d.0 .0 = k,
                        (2, 3, Some(d)) => d.1 .1 = s,
                        (2, 4, Some(d)) => d.0 .1 = s,
                        _ => {}
                    }
                }
            }
            Su::Dong(ten, vt, sau) => {
                truong = 0;
                if matches!(ten_goc(ten), "from" | "to") {
                    trong = 0;
                }
                if mo == Some(sau) {
                    mo = None;
                    if let Some(n) = v.neo.last_mut() {
                        n.vt.end = vt.end;
                    }
                }
            }
        }
        Ok(())
    })?;
    v.neo.retain(|n| !n.anh.is_empty());
    Ok(v)
}

// ---------------------------------------------------------------- ghi

/// Bề ngang, cao của ảnh JPEG.
pub fn co_jpeg(b: &[u8]) -> Option<(u32, u32)> {
    if !b.starts_with(&[0xFF, 0xD8]) {
        return None;
    }
    let mut i = 2;
    loop {
        while *b.get(i)? != 0xFF {
            i += 1;
        }
        while *b.get(i)? == 0xFF {
            i += 1;
        }
        let m = b[i];
        i += 1;
        if m == 0x01 || (0xD0..=0xD8).contains(&m) {
            continue;
        }
        let dai = u16::from_be_bytes([*b.get(i)?, *b.get(i + 1)?]) as usize;
        if (0xC0..=0xCF).contains(&m) && ![0xC4, 0xC8, 0xCC].contains(&m) {
            let h = u16::from_be_bytes([*b.get(i + 3)?, *b.get(i + 4)?]) as u32;
            let w = u16::from_be_bytes([*b.get(i + 5)?, *b.get(i + 6)?]) as u32;
            return (w > 0 && h > 0).then_some((w, h));
        }
        i += dai.max(2);
    }
}

#[derive(Clone, Copy, Debug, Default)]
pub struct TuyChon {
    /// Ô đã có ảnh: thay ảnh cũ (không thì báo lỗi)
    pub thay: bool,
    /// Nâng dòng thấp hơn mức này (pt) lên bằng mức này
    pub cao: Option<f64>,
}

const DAU: &str = "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\n";

/// Trả về file mới. File cũ chép nguyên, trừ các phần phải khai báo ảnh.
pub fn chen(b: &[u8], trang: &str, viec: &[Viec], tc: TuyChon) -> Result<Vec<u8>, String> {
    let mut f = Tep::mo(b)?;
    let t = f.trang(trang)?;
    let xml = f.xml(&t.phan)?;
    // Ô gộp có thể đưa ảnh lên dòng trên: đọc các ô gộp trước, rồi mới biết dòng nào cần giữ chi tiết
    let gop = doc_trang(&xml, &HashSet::new())?.gop;
    let can: HashSet<u32> = viec.iter().map(|v| o_that(&gop, v.o).0).collect();
    let ct = f.chi_tiet(&xml, &can)?;
    let (r_ns, ve_ns, a_ns) = if ct.strict {
        ("http://purl.oclc.org/ooxml/officeDocument/relationships", "http://purl.oclc.org/ooxml/drawingml/spreadsheetDrawing", "http://purl.oclc.org/ooxml/drawingml/main")
    } else {
        (
            "http://schemas.openxmlformats.org/officeDocument/2006/relationships",
            "http://schemas.openxmlformats.org/drawingml/2006/spreadsheetDrawing",
            "http://schemas.openxmlformats.org/drawingml/2006/main",
        )
    };

    // Ô gộp thì về ô góc; hai ảnh không cùng một ô
    let mut o_moi = HashSet::new();
    let mut ds = Vec::with_capacity(viec.len());
    for v in viec {
        let o = o_that(&ct.gop, v.o);
        if !o_moi.insert(o) {
            return Err(format!("Có hai ảnh cùng vào ô {}.", ten_o(o)));
        }
        ds.push((o, v.jpeg));
    }
    if ds.is_empty() {
        return Err("Chưa có ảnh nào để chèn.".into());
    }

    // Phần mới hoặc phần sửa: tên → nội dung
    let mut phan: BTreeMap<String, Vec<u8>> = BTreeMap::new();
    let mut sua = Sua::default();

    // Chiều cao dòng
    let mut cao: HashMap<u32, f64> = HashMap::new();
    if let Some(h) = tc.cao.filter(|h| (1.0..=409.0).contains(h)) {
        for (o, _) in &ds {
            let gop = ct.gop.iter().any(|g| g.0 == *o && g.1 .0 > g.0 .0);
            if !gop && ct.cao_dong(o.0) < h {
                cao.insert(o.0, h);
            }
        }
    }
    let mut kieu_o: HashMap<O, u32> = HashMap::new();
    if let Some(p) = f.phan_cua_so("/styles")? {
        let s = f.xml(&p)?;
        let cu: Vec<(O, u32)> = ds.iter().map(|(o, _)| (*o, ct.kieu_o(*o))).collect();
        if let Some((s, moi)) = kieu_giua(&s, &cu.iter().map(|c| c.1).collect())? {
            phan.insert(p, s);
            kieu_o = cu.into_iter().filter_map(|(o, k)| Some((o, *moi.get(&k)?))).collect();
        }
    }
    sua_dong(&xml, &ct, &cao, &kieu_o, &mut sua)?;

    // Bản vẽ của trang: dùng cái đang có hoặc tạo mới
    let qh = f.quan_he(&t.phan)?;
    let ve_cu = match &ct.ve {
        Some(id) => Some(qh.iter().find(|q| q.id == *id).and_then(|q| q.dich.clone()).filter(|p| f.co(p)).ok_or(HONG)?),
        None => None,
    };
    let ten: HashSet<String> = f.z.file_names().flatten().map(|n| n.to_lowercase()).collect();
    let so_moi = |dau: &str| (1u32..).find(|i| !ten.iter().any(|n| n.strip_prefix(&format!("{dau}{i}")).is_some_and(|d| d.starts_with('.')))).unwrap_or(1);
    let goc = f.so_tinh()?.rsplit_once('/').map(|(d, _)| format!("{d}/")).unwrap_or_default();
    let (ve, ve_xml) = match &ve_cu {
        Some(p) => (p.clone(), f.xml(p)?),
        None => (
            format!("{goc}drawings/drawing{}.xml", so_moi(&format!("{goc}drawings/drawing"))),
            format!("{DAU}<xdr:wsDr xmlns:xdr=\"{ve_ns}\" xmlns:a=\"{a_ns}\" xmlns:r=\"{r_ns}\"></xdr:wsDr>").into_bytes(),
        ),
    };
    let co = doc_ve(&ve_xml)?;
    let mut bo = Sua::default();
    for n in co.neo.iter().filter(|n| o_moi.contains(&ct.o_cua(n))) {
        if !tc.thay || !n.thay_duoc {
            return Err(format!("Ô {} đã có ảnh.", ten_o(ct.o_cua(n))));
        }
        bo.0.push((n.vt.clone(), String::new()));
    }
    let trong_o: Vec<O> = ct.vm.iter().map(|v| v.0).filter(|o| o_moi.contains(o)).collect();
    if !trong_o.is_empty() {
        return Err(format!("Ô {} đang có ảnh đặt trong ô bằng Excel. Hãy xóa ảnh đó trước.", ten_o(trong_o[0])));
    }

    // Ảnh và quan hệ của bản vẽ
    let qv = f.quan_he(&ve)?;
    let id_moi = |q: &[QuanHe]| MaMoi { co: q.iter().map(|q| q.id.clone()).collect(), i: 0 };
    let mut ids = id_moi(&qv);
    let mut media = so_moi(&format!("{goc}media/image"));
    let (mut neo, mut qh_anh, mut id_hinh) = (String::new(), String::new(), co.id_lon);
    for (o, jpeg) in &ds {
        let (w, h) = co_jpeg(jpeg).ok_or("Có ảnh không đọc được.")?;
        let (cac_cot, cac_dong) = ct.co_o(*o, &cao);
        let (rong, dai): (f64, f64) = (cac_cot.iter().sum(), cac_dong.iter().sum());
        if rong < 1.0 || dai < 1.0 {
            return Err(format!("Ô {} đang bị ẩn. Hãy hiện cột, dòng đó trước.", ten_o(*o)));
        }
        let ty = (rong / w as f64).min(dai / h as f64);
        let (cx, cy) = (((w as f64 * ty).floor() as i64).max(1) * EMU, ((h as f64 * ty).floor() as i64).max(1) * EMU);
        // Nằm giữa: ô gộp thì điểm đầu có thể rơi vào cột, dòng sau
        let giua = |cac: &[f64], dai: f64, co: i64| {
            let mut con = (dai as i64 * EMU - co) / 2;
            let mut i = 0;
            while i + 1 < cac.len() && con >= cac[i] as i64 * EMU {
                con -= cac[i] as i64 * EMU;
                i += 1;
            }
            (i as u32, con.max(0))
        };
        let ((c0, lech_c), (d0, lech_d)) = (giua(&cac_cot, rong, cx), giua(&cac_dong, dai, cy));
        while ten.iter().any(|n| n.starts_with(&format!("{goc}media/image{media}.").to_lowercase())) {
            media += 1;
        }
        let ten_anh = format!("image{media}.jpg");
        let duong = format!("{goc}media/{ten_anh}");
        media += 1;
        id_hinh += 1;
        let id = ids.moi();
        qh_anh += &format!("<Relationship Id=\"{id}\" Type=\"{r_ns}/image\" Target=\"{}\"/>", thoat(&tuong_doi(&ve, &duong)));
        neo += &format!(
            "<xdr:oneCellAnchor xmlns:xdr=\"{ve_ns}\" xmlns:a=\"{a_ns}\" xmlns:r=\"{r_ns}\"><xdr:from><xdr:col>{}</xdr:col><xdr:colOff>{lech_c}</xdr:colOff><xdr:row>{}</xdr:row><xdr:rowOff>{lech_d}</xdr:rowOff></xdr:from>\
             <xdr:ext cx=\"{cx}\" cy=\"{cy}\"/><xdr:pic><xdr:nvPicPr><xdr:cNvPr id=\"{id_hinh}\" name=\"{ten_anh}\"/><xdr:cNvPicPr preferRelativeResize=\"0\"/></xdr:nvPicPr>\
             <xdr:blipFill><a:blip cstate=\"print\" r:embed=\"{id}\"/><a:stretch><a:fillRect/></a:stretch></xdr:blipFill>\
             <xdr:spPr><a:prstGeom prst=\"rect\"><a:avLst/></a:prstGeom><a:noFill/></xdr:spPr></xdr:pic><xdr:clientData fLocksWithSheet=\"0\"/></xdr:oneCellAnchor>",
            o.1 + c0, o.0 + d0
        );
        phan.insert(duong, jpeg.to_vec());
    }
    phan.insert(ve.clone(), them_vao_goc(&bo.ap(&ve_xml), "", &neo)?);
    let mut them_qh = |f: &mut Tep, p: &str, moi: &str| -> Result<(), String> {
        let tep = tep_quan_he(p);
        let cu = if f.co(&tep) { f.xml(&tep)? } else { format!("{DAU}<Relationships xmlns=\"http://schemas.openxmlformats.org/package/2006/relationships\"></Relationships>").into_bytes() };
        phan.insert(tep, them_vao_goc(&cu, "", moi)?);
        Ok(())
    };
    them_qh(&mut f, &ve, &qh_anh)?;
    if ve_cu.is_none() {
        let id = id_moi(&qh).moi();
        them_qh(&mut f, &t.phan, &format!("<Relationship Id=\"{id}\" Type=\"{r_ns}/drawing\" Target=\"{}\"/>", thoat(&tuong_doi(&t.phan, &ve))))?;
        sua.chen(ct.cho_ve, format!("<{}drawing xmlns:r=\"{r_ns}\" r:id=\"{id}\"/>", ct.tien_to));
    }
    phan.insert(t.phan.clone(), sua.ap(&xml));

    // Khai báo kiểu nội dung
    const KIEU: &str = "[Content_Types].xml";
    let kieu = f.xml(KIEU)?;
    let mut co_jpg = false;
    duyet(&kieu, |e| {
        if let Su::Mo(t) = e {
            co_jpg |= ten_goc(&t.ten) == "Default" && t.lay("Extension").is_some_and(|x| x.eq_ignore_ascii_case("jpg"));
        }
        Ok(())
    })?;
    let dau = if co_jpg { "" } else { "<Default Extension=\"jpg\" ContentType=\"image/jpeg\"/>" };
    let cuoi = if ve_cu.is_some() { String::new() } else { format!("<Override PartName=\"/{}\" ContentType=\"application/vnd.openxmlformats-officedocument.drawing+xml\"/>", thoat(&ve)) };
    let kieu = them_vao_goc(&kieu, dau, &cuoi)?;

    // Phần riêng của Google nhớ trạng thái cũ của file: bỏ đi để Google đọc lại file (thử với người dùng 25/12/2026)
    let wb = f.so_tinh()?;
    let rieng = f.quan_he(&wb)?.into_iter().find(|q| q.loai == "http://customschemas.google.com/relationships/workbookmetadata").and_then(|q| q.dich);
    let mut xoa = HashSet::new();
    let kieu = match rieng {
        Some(p) => {
            let tep = tep_quan_he(&wb);
            let (x, r) = (f.xml(&wb)?, f.xml(&tep)?);
            phan.insert(wb.clone(), bo_the(&x, |t| ten_goc(&t.ten) == "ext" && t.lay("uri").is_some_and(|u| u.starts_with("GoogleSheetsCustomData")))?);
            phan.insert(tep, bo_the(&r, |t| t.lay("Type") == Some("http://customschemas.google.com/relationships/workbookmetadata"))?);
            let k = bo_the(&kieu, |t| t.lay("PartName").is_some_and(|n| n.trim_start_matches('/') == p))?;
            xoa.insert(p);
            k
        }
        None => kieu,
    };
    phan.insert(KIEU.into(), kieu);
    f.ghi(phan, &xoa)
}

/// Làm trống các ô `o` (giữ kiểu ô) và bỏ link bấm được của chúng; phần khác của file giữ nguyên.
pub fn bo_chu(b: &[u8], trang: &str, o: &HashSet<O>) -> Result<Vec<u8>, String> {
    let mut f = Tep::mo(b)?;
    let t = f.trang(trang)?;
    let xml = f.xml(&t.phan)?;
    let mut s = Sua::default();
    let mut dang: Option<(usize, String)> = None;
    duyet(&xml, |e| {
        match e {
            Su::Mo(t) if t.sau == 3 && ten_goc(&t.ten) == "c" && !t.rong && t.lay("r").and_then(doc_o).is_some_and(|x| o.contains(&x)) => {
                let kieu = t.lay("s").map(|k| format!(" s=\"{}\"", thoat(k))).unwrap_or_default();
                dang = Some((t.vt.start, format!("<{} r=\"{}\"{kieu}/>", t.ten, thoat(t.lay("r").unwrap_or_default()))));
            }
            Su::Dong(_, vt, 3) => {
                if let Some((tu, moi)) = dang.take() {
                    s.0.push((tu..vt.end, moi));
                }
            }
            _ => {}
        }
        Ok(())
    })?;
    let xml = s.ap(&xml);
    // `<hyperlinks>` không được rỗng: hết link thì bỏ cả khung
    let cua = |t: &The| ten_goc(&t.ten) == "hyperlink" && t.lay("ref").and_then(doc_o).is_some_and(|x| o.contains(&x));
    let (mut co, mut bo) = (0, 0);
    duyet(&xml, |e| {
        if let Su::Mo(t) = e {
            co += (ten_goc(&t.ten) == "hyperlink") as u32;
            bo += cua(t) as u32;
        }
        Ok(())
    })?;
    let xml = bo_the(&xml, |t| if co == bo && co > 0 { ten_goc(&t.ten) == "hyperlinks" } else { cua(t) })?;
    const KIEU: &str = "[Content_Types].xml";
    let kieu = f.xml(KIEU)?;
    f.ghi(BTreeMap::from([(t.phan, xml), (KIEU.into(), kieu)]), &HashSet::new())
}

/// Cấp mã quan hệ chưa dùng.
struct MaMoi {
    co: HashSet<String>,
    i: u32,
}
impl MaMoi {
    fn moi(&mut self) -> String {
        loop {
            self.i += 1;
            let id = format!("rId{}", self.i);
            if !self.co.contains(&id) {
                return id;
            }
        }
    }
}

/// Bỏ trọn các thẻ thỏa `chon`; thẻ `extLst` thành rỗng thì bỏ luôn.
fn bo_the(xml: &[u8], chon: impl Fn(&The) -> bool) -> Result<Vec<u8>, String> {
    let mut s = Sua::default();
    let mut dang: Option<(usize, usize)> = None;
    // extLst: (độ sâu, vị trí đầu, số thẻ con, số thẻ con bị bỏ)
    let mut ext: Option<(usize, usize, u32, u32)> = None;
    duyet(xml, |e| {
        match e {
            Su::Mo(t) if dang.is_none() => {
                let bo = chon(t);
                if let Some(x) = ext.as_mut().filter(|x| x.0 + 1 == t.sau) {
                    x.2 += 1;
                    x.3 += bo as u32;
                }
                if bo {
                    if t.rong { s.0.push((t.vt.clone(), String::new())) } else { dang = Some((t.sau, t.vt.start)) }
                } else if ten_goc(&t.ten) == "extLst" && !t.rong && ext.is_none() {
                    ext = Some((t.sau, t.vt.start, 0, 0));
                }
            }
            Su::Dong(_, vt, sau) => {
                if let Some((d, tu)) = dang.filter(|d| d.0 == sau) {
                    debug_assert_eq!(d, sau);
                    s.0.push((tu..vt.end, String::new()));
                    dang = None;
                } else if let Some((_, tu, n, b)) = ext.filter(|x| x.0 == sau) {
                    if n > 0 && n == b {
                        s.0.retain(|(v, _)| v.start < tu);
                        s.0.push((tu..vt.end, String::new()));
                    }
                    ext = None;
                }
            }
            _ => {}
        }
        Ok(())
    })?;
    Ok(s.ap(xml))
}

impl ChiTiet {
    /// Số kiểu đang áp cho ô: của ô, của dòng, rồi của cột.
    fn kieu_o(&self, o: O) -> u32 {
        let d = self.dong_o(o.0);
        d.and_then(|d| d.o.iter().find(|x| x.cot == o.1).map(|x| x.kieu.unwrap_or(0)).or(d.kieu))
            .or_else(|| self.cot.iter().find(|x| (x.tu..=x.den).contains(&o.1)).and_then(|x| x.kieu))
            .unwrap_or(0)
    }
}

/// Thêm bản canh giữa của các kiểu `cu` vào `styles.xml`. Trả về file mới và số kiểu cũ → mới.
fn kieu_giua(xml: &[u8], cu: &HashSet<u32>) -> Result<Option<(Vec<u8>, HashMap<u32, u32>)>, String> {
    // Từng <xf> trong <cellXfs>: thẻ mở, thẻ rỗng hay không, ruột, thẻ <alignment> bên trong
    struct Xf {
        ten: String,
        tt: Vec<(String, String)>,
        ruot: Range<usize>,
        can: Option<(Range<usize>, Vec<(String, String)>)>,
    }
    let (mut xf, mut trong, mut goc, mut cuoi): (Vec<Xf>, bool, Option<Range<usize>>, usize) = (vec![], false, None, 0);
    let mut dang_can = false;
    duyet(xml, |e| {
        match e {
            Su::Mo(t) => match (t.sau, ten_goc(&t.ten)) {
                (1, x) => {
                    trong = x == "cellXfs" && !t.rong;
                    if trong {
                        goc = Some(t.vt.clone());
                    }
                }
                (2, "xf") if trong => xf.push(Xf { ten: t.ten.clone(), tt: t.tt.clone(), ruot: t.vt.end..t.vt.end, can: None }),
                (3, "alignment") if trong => {
                    if let Some(x) = xf.last_mut() {
                        x.can = Some((t.vt.clone(), t.tt.clone()));
                        dang_can = !t.rong;
                    }
                }
                _ => {}
            },
            Su::Dong(_, vt, 3) if trong && dang_can => {
                if let Some(c) = xf.last_mut().and_then(|x| x.can.as_mut()) {
                    c.0.end = vt.end;
                }
                dang_can = false;
            }
            Su::Dong(_, vt, 2) if trong => {
                if let Some(x) = xf.last_mut() {
                    x.ruot.end = vt.start;
                }
            }
            Su::Dong(_, vt, 1) if trong => {
                cuoi = vt.start;
                trong = false;
            }
            _ => {}
        }
        Ok(())
    })?;
    let Some(goc) = goc.filter(|_| cuoi > 0) else { return Ok(None) };
    let viet = |ten: &str, tt: &[(String, String)], bo: &[&str], them: &str| {
        let giu: String = tt.iter().filter(|(k, _)| !bo.contains(&k.as_str())).map(|(k, v)| format!(" {k}=\"{}\"", thoat(v))).collect();
        format!("<{ten}{giu}{them}")
    };
    let mut ds: Vec<u32> = cu.iter().copied().collect();
    ds.sort_unstable();
    let (mut moi, mut them) = (HashMap::new(), String::new());
    for k in ds {
        let Some(x) = xf.get(k as usize) else { continue };
        let tt = |n: &str| x.can.as_ref().and_then(|c| c.1.iter().find(|(t, _)| t == n)).map(|t| t.1.as_str());
        if tt("horizontal") == Some("center") && tt("vertical") == Some("center") {
            continue;
        }
        let dau = x.ten.strip_suffix("xf").unwrap_or_default();
        let can = viet(&format!("{dau}alignment"), x.can.as_ref().map_or(&[], |c| c.1.as_slice()), &["horizontal", "vertical", "indent", "relativeIndent", "justifyLastLine"], " horizontal=\"center\" vertical=\"center\"/>");
        // <alignment> đứng trước <protection>, <extLst>
        let doan = |v: Range<usize>| String::from_utf8_lossy(&xml[v]).into_owned();
        let con = match &x.can {
            Some(c) => doan(x.ruot.start..c.0.start) + &doan(c.0.end..x.ruot.end),
            None => doan(x.ruot.clone()),
        };
        moi.insert(k, (xf.len() + moi.len()) as u32);
        them += &format!("{}{can}{con}</{}>", viet(&x.ten, &x.tt, &["applyAlignment"], " applyAlignment=\"1\">"), x.ten);
    }
    if moi.is_empty() {
        return Ok(None);
    }
    let mut s = Sua::default();
    let mo = std::str::from_utf8(&xml[goc.clone()]).map_err(|_| HONG)?;
    let ten = mo[1..].split(|c: char| c.is_whitespace() || c == '>').next().unwrap_or("cellXfs");
    s.0.push((goc, format!("<{ten} count=\"{}\">", xf.len() + moi.len())));
    s.chen(cuoi, them);
    Ok(Some((s.ap(xml), moi)))
}

/// Viết lại một thẻ mở: giữ mọi thuộc tính trừ `bo`, thêm `them`. Trả về phần chưa có dấu đóng, và thẻ có rỗng không.
fn viet_lai(the: &[u8], bo: &[&str], them: &str) -> Result<(String, bool), String> {
    let mut r = Reader::from_reader(the);
    r.config_mut().check_end_names = false;
    let (e, rong) = match r.read_event().map_err(|_| HONG)? {
        Event::Start(e) => (e, false),
        Event::Empty(e) => (e, true),
        _ => return Err(HONG.into()),
    };
    let mut moi = format!("<{}", e.name().as_ref());
    for a in e.attributes().with_checks(false) {
        let a = a.map_err(|_| HONG)?;
        if !bo.contains(&a.key.as_ref()) {
            moi += &format!(" {}=\"{}\"", a.key.as_ref(), a.value.replace('"', "&quot;"));
        }
    }
    Ok((moi + them, rong))
}

/// Đặt chiều cao dòng `cao` và kiểu ô `kieu`; dòng, ô chưa có trong file thì thêm vào đúng thứ tự.
fn sua_dong(xml: &[u8], ct: &ChiTiet, cao: &HashMap<u32, f64>, kieu: &HashMap<O, u32>, sua: &mut Sua) -> Result<(), String> {
    let p = &ct.tien_to;
    let mut dong: BTreeMap<u32, BTreeMap<u32, u32>> = cao.keys().map(|d| (*d, BTreeMap::new())).collect();
    for (o, k) in kieu {
        dong.entry(o.0).or_default().insert(o.1, *k);
    }
    // Chỗ chèn → chữ chèn trước nội dung sẵn có ở chỗ đó
    let mut cho: BTreeMap<usize, String> = BTreeMap::new();
    let mut moi_het = String::new();
    let (vt_dl, rong_dl, cuoi_dl) = ct.du_lieu.clone().ok_or(HONG)?;
    for (d, o) in dong {
        let ht = cao.get(&d).map(|h| format!(" ht=\"{h}\" customHeight=\"1\"")).unwrap_or_default();
        let bo: &[&str] = if ht.is_empty() { &["spans"] } else { &["spans", "ht", "customHeight"] };
        let o_moi = |c: u32, k: u32| format!("<{p}c r=\"{}\" s=\"{k}\"/>", ten_o((d, c)));
        let Some(x) = ct.dong_o(d) else {
            let nd = format!("<{p}row r=\"{}\"{ht}>{}</{p}row>", d + 1, o.iter().map(|(c, k)| o_moi(*c, *k)).collect::<String>());
            if rong_dl {
                moi_het += &nd;
            } else {
                let tai = ct.dong.iter().filter(|x| x.r > d).map(|x| x.vt.start).min().unwrap_or(cuoi_dl);
                cho.entry(tai).or_default().push_str(&nd);
            }
            continue;
        };
        let (mo, _) = viet_lai(&xml[x.vt.clone()], bo, &ht)?;
        if x.rong {
            let nd: String = o.iter().map(|(c, k)| o_moi(*c, *k)).collect();
            let ten = mo[1..].split(' ').next().unwrap_or("row");
            sua.0.push((x.vt.clone(), format!("{mo}>{nd}</{ten}>")));
            continue;
        }
        sua.0.push((x.vt.clone(), format!("{mo}>")));
        for (c, k) in o {
            match x.o.iter().find(|y| y.cot == c) {
                Some(y) => {
                    let (m, r) = viet_lai(&xml[y.vt.clone()], &["s"], &format!(" s=\"{k}\""))?;
                    sua.0.push((y.vt.clone(), format!("{m}{}", if r { "/>" } else { ">" })));
                }
                None => {
                    let tai = x.o.iter().filter(|y| y.cot > c).map(|y| y.vt.start).min().unwrap_or(x.cuoi);
                    cho.entry(tai).or_default().push_str(&o_moi(c, k));
                }
            }
        }
    }
    if rong_dl && !moi_het.is_empty() {
        sua.0.push((vt_dl, format!("<{p}sheetData>{moi_het}</{p}sheetData>")));
    }
    // Chỗ chèn trùng với đầu một thẻ đang được viết lại: ghép vào cùng một chỗ sửa
    for (tai, moi) in cho {
        match sua.0.iter_mut().find(|(v, _)| v.start == tai) {
            Some((_, m)) => *m = format!("{moi}{m}"),
            None => sua.chen(tai, moi),
        }
    }
    Ok(())
}

/// (4, 2) → "C5".
pub fn ten_o(o: O) -> String {
    format!("{}{}", crate::server::sheets::column_letter(o.1 as usize), o.0 + 1)
}

impl Tep<'_> {
    /// Gói mới: `[Content_Types].xml` đứng đầu, phần không đổi chép nguyên byte đã nén.
    fn ghi(&mut self, mut phan: BTreeMap<String, Vec<u8>>, xoa: &HashSet<String>) -> Result<Vec<u8>, String> {
        const LOI: &str = "Không tạo được file Excel.";
        let mut w = ZipWriter::new(Cursor::new(Vec::with_capacity(self.dai + phan.values().map(Vec::len).sum::<usize>())));
        let nen = |ten: &str| SimpleFileOptions::default().compression_method(if ten.ends_with(".jpg") { CompressionMethod::Stored } else { CompressionMethod::Deflated });
        let them = |w: &mut ZipWriter<Cursor<Vec<u8>>>, ten: &str, nd: &[u8]| -> Result<(), String> {
            w.start_file(ten, nen(ten)).map_err(|_| LOI)?;
            w.write_all(nd).map_err(|_| LOI.to_string())
        };
        if let Some(k) = phan.remove("[Content_Types].xml") {
            them(&mut w, "[Content_Types].xml", &k)?;
        }
        for i in 0..self.z.len() {
            let x = self.z.by_index_raw(i).map_err(|_| HONG)?;
            let ten = x.name().map_err(|_| HONG)?.to_string();
            if ten == "[Content_Types].xml" || xoa.contains(&ten) {
                continue;
            }
            match phan.remove(&ten) {
                Some(nd) => {
                    drop(x);
                    them(&mut w, &ten, &nd)?;
                }
                None => w.raw_copy_file(x).map_err(|_| LOI)?,
            }
        }
        for (ten, nd) in phan {
            them(&mut w, &ten, &nd)?;
        }
        Ok(w.finish().map_err(|_| LOI)?.into_inner())
    }
}

//! Link ảnh có sẵn trong bảng: tìm link ở từng ô, tải ảnh về (người dùng yêu cầu 26/12/2026).

use std::collections::BTreeMap;
use std::net::SocketAddr;
use std::time::Duration;

use super::drive::{doc_link, Drive, MIME_THU_MUC};
use super::xlsx::Tep;
use crate::server::security::is_internal_ip;
use crate::tool::kieu_chen_anh::{AnhDrive, LinkTrongO};

/// Một ảnh tải về tối đa.
const MB_ANH_GOC: usize = 25;
const CHUYEN_TOI_DA: usize = 5;

const APPSHEET: &str = "https://www.appsheet.com/image/getimageurl?";

/// Các link http, https trong một đoạn chữ. Nhiều link cách nhau bằng khoảng trắng, xuống dòng, dấu phẩy, chấm phẩy.
fn link_trong_chu(s: &str) -> Vec<String> {
    let thuong = s.to_ascii_lowercase();
    // Link AppSheet viết tay có thể để nguyên khoảng trắng trong tên bảng, tên file: cả ô là một link
    if thuong.trim_start().starts_with(APPSHEET) && thuong.matches("://").count() == 1 && !s.trim().contains('\n') {
        return vec![s.trim().to_string()];
    }
    let dau: Vec<usize> = thuong.match_indices("http").map(|x| x.0).filter(|i| ["http://", "https://"].iter().any(|d| thuong[*i..].starts_with(d))).collect();
    let mut ra: Vec<String> = Vec::new();
    let mut het = 0;
    for (k, i) in dau.iter().enumerate() {
        // "https://a/?url=https://b": link thứ hai nằm trong link đầu
        if *i < het {
            continue;
        }
        let mut cuoi = s[*i..].find(|c: char| c.is_whitespace() || "\"<>|".contains(c)).map_or(s.len(), |n| i + n);
        if let Some(n) = dau[k + 1..].iter().find(|n| **n < cuoi && s[..**n].ends_with([',', ';'])) {
            cuoi = *n;
        }
        het = cuoi;
        let l = s[*i..cuoi].trim_end_matches([',', ';', '.', ')', '\'']);
        if l.len() > "https://".len() && !ra.iter().any(|x| x == l) {
            ra.push(l.to_string());
        }
    }
    ra
}

/// Link viết thẳng trong công thức IMAGE("…"), HYPERLINK("…"). Link ghép từ ô khác thì bỏ qua, không đoán.
fn link_trong_cong_thuc(f: &str) -> Option<String> {
    // Google Sheet xuất ra Excel: IFERROR(__xludf.DUMMYFUNCTION("IMAGE(""https://…"")"),"")
    let f = if f.contains("DUMMYFUNCTION(") { f.replace("\"\"", "\"") } else { f.to_string() };
    let hoa = f.to_ascii_uppercase();
    ["IMAGE(", "HYPERLINK("].iter().find_map(|h| {
        let sau = f[hoa.find(h)? + h.len()..].trim_start().strip_prefix('"')?;
        let (l, con) = sau.split_once('"')?;
        let dut = con.trim_start().starts_with([',', ';', ')']);
        let l = l.trim();
        (dut && (l.starts_with("http://") || l.starts_with("https://"))).then(|| l.to_string())
    })
}

/// Các ô có link trong `max_rows` dòng, `max_cols` cột đầu của trang, theo thứ tự dòng.
pub fn cac_link(nd: &[u8], trang: &str, max_rows: u32, max_cols: u32) -> Result<Vec<LinkTrongO>, String> {
    let mut o: BTreeMap<(u32, u32), Vec<String>> = BTreeMap::new();
    for (d, c, s, cong_thuc) in crate::server::doc_bang::o_co_link(nd, trang, max_rows, max_cols)? {
        let l = if cong_thuc {
            link_trong_cong_thuc(&s).into_iter().collect()
        } else if crate::server::doc_bang::la_file_anh(&s) {
            vec![s.trim().to_string()]
        } else {
            link_trong_chu(&s)
        };
        if !l.is_empty() {
            o.entry((d, c)).or_insert(l);
        }
    }
    let mut t = Tep::mo(nd)?;
    let tr = t.trang(trang)?;
    for (vt, l) in t.lien_ket(&tr)? {
        if vt.0 < max_rows && vt.1 < max_cols && (l.starts_with("http://") || l.starts_with("https://")) {
            o.entry(vt).or_insert_with(|| vec![l]);
        }
    }
    Ok(o.into_iter().map(|((dong, cot), l)| LinkTrongO { dong, cot, so: l.len() as u32, link: l.into_iter().next().unwrap_or_default() }).collect())
}

/// Đường dẫn file ảnh của một ô: chính nó, hoặc phần `fileName` trong link AppSheet.
fn duong_dan(s: &str) -> Option<String> {
    let s = s.trim();
    if crate::server::doc_bang::la_file_anh(s) {
        return Some(s.replace('\\', "/"));
    }
    let u = reqwest::Url::parse(s).ok().filter(|u| u.host_str().is_some_and(|h| h.ends_with("appsheet.com")))?;
    let f = u.query_pairs().find(|(k, _)| k.eq_ignore_ascii_case("fileName"))?.1.trim().to_string();
    (!f.is_empty()).then_some(f)
}

/// Tìm file ảnh trong một thư mục Drive theo đường dẫn ghi ở từng ô. `thu_muc`: chính thư mục chứa ảnh, hoặc thư mục cha của nó.
/// Trả về theo thứ tự `duong`: (ID ảnh, lỗi). Tên phải trùng cả tên file; hai file cùng tên thì không chọn.
pub async fn tim_trong_thu_muc(thu_muc: &str, duong: &[String]) -> Result<Vec<(String, String)>, String> {
    let d = Drive::noi().await?;
    let goc = doc_link(thu_muc)?;
    let ten_goc = d.ten_thu_muc(&goc).await?;
    let cat: Vec<Option<(String, String)>> = duong.iter().map(|s| duong_dan(s).map(|p| p.rsplit_once('/').map_or((String::new(), p.clone()), |(a, b)| (a.to_string(), b.to_string())))).collect();
    // Mỗi thư mục trong bảng: tên file (chữ thường) → các ID
    let mut kho: BTreeMap<String, Result<BTreeMap<String, Vec<String>>, String>> = BTreeMap::new();
    let cac: std::collections::BTreeSet<&String> = cat.iter().flatten().map(|x| &x.0).collect();
    if cac.len() > 20 {
        return Err("Cột này dẫn tới hơn 20 thư mục khác nhau. Hãy chọn cột khác.".into());
    }
    for tm in cac {
        crate::server::tien_do::bao("Đang tìm ảnh trong thư mục Drive", 0, 0);
        let mut id = goc.clone();
        let mut buoc: Vec<&str> = tm.split('/').map(str::trim).filter(|x| !x.is_empty()).collect();
        // Link người dùng dán có thể là thư mục cuối của đường dẫn, hoặc một thư mục nằm trên nó
        if let Some(k) = buoc.iter().rposition(|b| b.to_lowercase() == ten_goc.to_lowercase()) {
            buoc.drain(..=k);
        }
        let mut thieu = None;
        for b in buoc {
            match d.thu_muc_con(&id, b).await? {
                Some(i) => id = i,
                None => {
                    thieu = Some(format!("Không thấy thư mục \"{b}\" trong \"{ten_goc}\"."));
                    break;
                }
            }
        }
        let r = match thieu {
            Some(e) => Err(e),
            None => {
                let (anh, con) = d.anh_trong(&id).await?;
                if con {
                    return Err(format!("Thư mục có hơn {} ảnh, app chưa tìm được hết.", anh.len()));
                }
                let mut m = BTreeMap::<String, Vec<String>>::new();
                for a in anh {
                    m.entry(a.ten.trim().to_lowercase()).or_default().push(a.id);
                }
                Ok(m)
            }
        };
        kho.insert(tm.clone(), r);
    }
    let sai = |s: &str| (String::new(), s.to_string());
    Ok(cat
        .iter()
        .map(|c| match c {
            None => sai("Ô này không có tên file ảnh."),
            Some((tm, f)) => match &kho[tm] {
                Err(e) => sai(e),
                Ok(m) => match m.get(&f.trim().to_lowercase()).map(Vec::as_slice) {
                    None | Some([]) => sai(&format!("Không thấy file \"{f}\" trong thư mục.")),
                    Some([i]) => (i.clone(), String::new()),
                    Some(v) => sai(&format!("Thư mục có {} file cùng tên \"{f}\", không biết lấy file nào.", v.len())),
                },
            },
        })
        .collect())
}

fn cua_drive(u: &reqwest::Url) -> bool {
    matches!(u.host_str(), Some("drive.google.com" | "docs.google.com" | "drive.usercontent.google.com"))
}

/// Số link ảnh dán một lần; nhiều hơn thì để trong cột của bảng.
const DAN_TOI_DA: usize = 100;

/// Tên ảnh lấy từ đuôi link: ".../TB-001.jpg?w=200" → "TB-001.jpg".
fn ten_tu_link(l: &str) -> String {
    let u = reqwest::Url::parse(l).ok();
    let cuoi = u.as_ref().and_then(|u| u.path_segments()?.rev().find(|s| !s.is_empty()).map(String::from));
    let Some(c) = cuoi else { return l.chars().take(80).collect() };
    // Chữ có dấu trong link viết dạng %C3%A1
    let (o, mut b, mut i) = (c.as_bytes(), Vec::with_capacity(c.len()), 0);
    while i < o.len() {
        match (o[i] == b'%').then(|| u8::from_str_radix(c.get(i + 1..i + 3)?, 16).ok()).flatten() {
            Some(v) => {
                b.push(v);
                i += 3;
            }
            None => {
                b.push(o[i]);
                i += 1;
            }
        }
    }
    String::from_utf8(b).unwrap_or(c)
}

/// Link người dùng dán vào ô lấy ảnh: link thư mục Google Drive, link từng ảnh trên Drive hoặc trên web. `true` = còn ảnh chưa lấy.
pub async fn cac_anh(s: &str) -> Result<(Vec<AnhDrive>, bool), String> {
    let mut l = link_trong_chu(s);
    if l.is_empty() {
        // Dán thẳng ID, hoặc link thiếu https://
        doc_link(s)?;
        l.push(s.trim().to_string());
    }
    if l.len() > DAN_TOI_DA {
        return Err(format!("Mỗi lần dán tối đa {DAN_TOI_DA} link. Nhiều hơn thì chọn “Link ảnh có trong bảng”."));
    }
    let (mut ra, mut con, mut drive) = (Vec::new(), false, None::<Drive>);
    for (k, x) in l.iter().enumerate() {
        crate::server::tien_do::bao("Đang mở link", k, if l.len() > 1 { l.len() } else { 0 });
        if reqwest::Url::parse(x).is_ok_and(|u| !cua_drive(&u)) {
            ra.push(AnhDrive { ten: ten_tu_link(x), link: x.clone(), ..Default::default() });
            continue;
        }
        let id = doc_link(x)?;
        let d = match drive.take() {
            Some(d) => d,
            None => Drive::noi().await?,
        };
        let t = d.tin(&id).await?;
        if t.mime == MIME_THU_MUC {
            let (a, c) = d.anh_trong(&id).await?;
            ra.extend(a);
            con |= c;
        } else if t.mime.starts_with("image/") {
            ra.push(AnhDrive { id, ten: t.ten, ..Default::default() });
        } else if t.la_sheet() || t.ten.to_lowercase().contains(".xls") {
            return Err(format!("\"{}\" là file bảng. Chọn “Trong một file bảng khác” rồi dán link này.", t.ten));
        } else {
            return Err(format!("\"{}\" không phải ảnh, cũng không phải thư mục.", t.ten));
        }
        drive = Some(d);
    }
    Ok((ra, con))
}

/// Tải ảnh theo link. Link Google Drive đọc bằng khóa của app; link khác tải thẳng, không cho trỏ vào mạng nội bộ.
pub async fn tai(link: &str) -> Result<Vec<u8>, String> {
    let mut u = reqwest::Url::parse(link.trim()).map_err(|_| "Link không hợp lệ.")?;
    if cua_drive(&u) {
        if u.path().contains("/folders/") {
            return Err("Link này là thư mục, không phải ảnh.".into());
        }
        return Drive::noi().await?.anh(&doc_link(u.as_str())?).await;
    }
    for _ in 0..=CHUYEN_TOI_DA {
        let mut r = goi(&u).await?;
        let ma = r.status().as_u16();
        if r.status().is_redirection() {
            let toi = r.headers().get(reqwest::header::LOCATION).and_then(|l| l.to_str().ok()).ok_or("Link chuyển hướng sai.")?;
            u = u.join(toi).map_err(|_| "Link chuyển hướng sai.")?;
            // Link rút gọn của một ảnh trên Drive: đọc bằng khóa của app
            if cua_drive(&u) && !u.path().contains("/folders/") {
                if let Ok(id) = doc_link(u.as_str()) {
                    return Drive::noi().await?.anh(&id).await;
                }
            }
            continue;
        }
        match ma {
            200..=299 => {}
            401 | 403 => return Err("Link cần đăng nhập hoặc không cho tải.".into()),
            404 | 410 => return Err("Link không còn ảnh.".into()),
            m => return Err(format!("Trang chứa ảnh trả lỗi {m}.")),
        }
        let mut b = Vec::new();
        while let Some(m) = r.chunk().await.map_err(|_| "Tải ảnh bị ngắt giữa chừng.")? {
            b.extend_from_slice(&m);
            if b.len() > MB_ANH_GOC * 1024 * 1024 {
                return Err(crate::components::gui_tep::qua_lon(MB_ANH_GOC));
            }
        }
        let dau = b.trim_ascii_start();
        if dau.is_empty() || dau.starts_with(b"<") {
            return Err("Link này mở ra trang web, không phải ảnh.".into());
        }
        return Ok(b);
    }
    Err("Link chuyển hướng quá nhiều lần.".into())
}

/// Gọi một địa chỉ, không tự chuyển hướng. Kết nối đúng địa chỉ IP đã kiểm.
async fn goi(u: &reqwest::Url) -> Result<reqwest::Response, String> {
    const KHONG_TOI: &str = "Không mở được link này.";
    if !matches!(u.scheme(), "http" | "https") {
        return Err("Link không hợp lệ.".into());
    }
    let ten = u.host_str().ok_or("Link không hợp lệ.")?;
    let cong = u.port_or_known_default().ok_or("Link không hợp lệ.")?;
    let ip: Vec<SocketAddr> = tokio::net::lookup_host((ten.trim_matches(['[', ']']), cong)).await.map_err(|_| KHONG_TOI)?.collect();
    // Máy thử (bản debug) được dùng 127.0.0.1; bản phát hành thì mọi địa chỉ phải là địa chỉ ngoài
    if ip.is_empty() || (!cfg!(debug_assertions) && ip.iter().any(|a| is_internal_ip(a.ip()))) {
        return Err(KHONG_TOI.into());
    }
    let c = reqwest::Client::builder()
        .no_proxy()
        .redirect(reqwest::redirect::Policy::none())
        .resolve_to_addrs(ten, &ip)
        .connect_timeout(Duration::from_secs(10))
        .timeout(Duration::from_secs(60))
        .build()
        .map_err(|_| KHONG_TOI)?;
    c.get(u.clone()).send().await.map_err(|e| {
        tracing::warn!("chèn ảnh: tải link lỗi: {}", e.without_url());
        KHONG_TOI.to_string()
    })
}

#[cfg(test)]
mod tests {
    use super::super::xlsx_tests::{tep, trang, TEN};
    use super::*;

    #[test]
    fn tim_link_trong_chu() {
        for (s, r) in [
            ("https://a.vn/x.jpg", vec!["https://a.vn/x.jpg"]),
            ("Ảnh: https://a.vn/x.jpg.", vec!["https://a.vn/x.jpg"]),
            ("https://a.vn/1.jpg, https://a.vn/2.jpg", vec!["https://a.vn/1.jpg", "https://a.vn/2.jpg"]),
            ("https://a.vn/1.jpg,https://a.vn/2.jpg;HTTPS://a.vn/3.jpg", vec!["https://a.vn/1.jpg", "https://a.vn/2.jpg", "HTTPS://a.vn/3.jpg"]),
            ("https://a.vn/i?w=1,2&url=https://b.vn/x.png", vec!["https://a.vn/i?w=1,2&url=https://b.vn/x.png"]),
            ("ftp://a.vn/x.jpg", vec![]),
            ("https://", vec![]),
        ] {
            assert_eq!(link_trong_chu(s), r, "{s}");
        }
    }

    #[test]
    fn duong_dan_appsheet() {
        let l = "https://www.appsheet.com/image/getimageurl?appName=App-1&tableName=DM%20TS&fileName=%E1%BA%A2NH%2FTB1.LINK%20HINH.0222.jpg";
        assert_eq!(duong_dan(l).as_deref(), Some("ẢNH/TB1.LINK HINH.0222.jpg"));
        assert_eq!(duong_dan("ẢNH/TB1.LINK HINH.0222.jpg").as_deref(), Some("ẢNH/TB1.LINK HINH.0222.jpg"));
        assert_eq!(duong_dan("https://a.vn/x.jpg?fileName=a.jpg"), None);
        assert_eq!(duong_dan("Máy bơm 1.5"), None);
        assert_eq!(link_trong_chu(l), [l]);
        let trong = "https://www.appsheet.com/image/getimageurl?appName=A&tableName=DM TS&fileName=ẢNH CC/TB1.LINK HINH.jpg";
        assert_eq!(link_trong_chu(trong), [trong]);
        assert_eq!(duong_dan(trong).as_deref(), Some("ẢNH CC/TB1.LINK HINH.jpg"));
    }

    #[test]
    fn tim_link_trong_cong_thuc() {
        for (s, r) in [
            ("IMAGE(\"https://a.vn/x.jpg\")", Some("https://a.vn/x.jpg")),
            ("_xlfn.IMAGE(\"https://a.vn/x.jpg\",\"\",1)", Some("https://a.vn/x.jpg")),
            ("HYPERLINK(\"https://a.vn/x.jpg\",\"Xem ảnh\")", Some("https://a.vn/x.jpg")),
            ("IFERROR(__xludf.DUMMYFUNCTION(\"IMAGE(\"\"https://a.vn/x.jpg\"\")\"),\"\")", Some("https://a.vn/x.jpg")),
            ("IMAGE(\"https://a.vn/\"&A2&\".jpg\")", None),
            ("HYPERLINK(A2,\"https://a.vn\")", None),
        ] {
            assert_eq!(link_trong_cong_thuc(s).as_deref(), r, "{s}");
        }
    }

    #[test]
    fn link_cua_tung_o() {
        let ruot = "<sheetData><row r=\"2\"><c r=\"A2\" t=\"str\"><v>TB1</v></c><c r=\"B2\" t=\"str\"><v>https://a.vn/1.jpg https://a.vn/1b.jpg</v></c></row>\
            <row r=\"3\"><c r=\"B3\" t=\"str\"><v>Xem ảnh</v></c></row><row r=\"4\"><c r=\"B4\"><f>IMAGE(\"https://a.vn/3.jpg\")</f><v>0</v></c></row></sheetData>\
            <hyperlinks><hyperlink ref=\"B3:B3\" r:id=\"rId5\"/><hyperlink ref=\"A2\" location=\"Trang2!A1\"/></hyperlinks>";
        let qh = "<Relationships xmlns=\"http://schemas.openxmlformats.org/package/2006/relationships\"><Relationship Id=\"rId5\" Type=\"x/hyperlink\" Target=\"https://a.vn/2.jpg?a=1&amp;b=2\" TargetMode=\"External\"/></Relationships>";
        let b = tep(&trang(ruot), &[("xl/worksheets/_rels/sheet1.xml.rels", qh.to_string())]);
        let l: Vec<_> = cac_link(&b, TEN, 3000, 80).unwrap().into_iter().map(|x| (x.dong, x.cot, x.link, x.so)).collect();
        assert_eq!(l, [(1, 1, "https://a.vn/1.jpg".to_string(), 2), (2, 1, "https://a.vn/2.jpg?a=1&b=2".into(), 1), (3, 1, "https://a.vn/3.jpg".into(), 1)]);
        assert!(cac_link(&b, TEN, 2, 80).unwrap().len() == 1, "ngoài số dòng đọc được thì bỏ");
    }

    #[tokio::test]
    async fn dan_link_anh_tren_web() {
        let (a, con) = cac_anh("https://a.vn/anh/TB-001.jpg?w=200\nhttps://a.vn/M%C3%A1y%20b%C6%A1m.png").await.unwrap();
        assert_eq!(a.iter().map(|x| x.ten.as_str()).collect::<Vec<_>>(), ["TB-001.jpg", "Máy bơm.png"]);
        assert!(!con && a[0].id.is_empty() && a[0].link == "https://a.vn/anh/TB-001.jpg?w=200");
        assert_eq!(ten_tu_link("https://a.vn/100%"), "100%");
        assert!(cac_anh("abc").await.is_err());
        assert!(cac_anh(&(0..101).map(|i| format!("https://a.vn/{i}.jpg ")).collect::<String>()).await.is_err());
    }

    #[tokio::test]
    async fn tu_choi_link_la() {
        for s in ["", "abc", "file:///etc/passwd", "https://drive.google.com/drive/folders/1AbCdEfGhIjKlMnOpQrStUv"] {
            assert!(tai(s).await.is_err(), "{s}");
        }
    }
}

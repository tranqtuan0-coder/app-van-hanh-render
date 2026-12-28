use std::collections::BTreeMap;
use std::io::{Cursor, Read, Write};

use super::xlsx::*;

/// Ảnh JPEG nhỏ nhất đủ để đọc kích thước.
pub fn jpeg(w: u16, h: u16) -> Vec<u8> {
    let mut b = vec![0xFF, 0xD8, 0xFF, 0xE0, 0, 4, 1, 2, 0xFF, 0xC0, 0, 11, 8];
    b.extend(h.to_be_bytes());
    b.extend(w.to_be_bytes());
    b.extend([1, 1, 0x11, 0, 0xFF, 0xD9]);
    b
}

const NS: &str = "http://schemas.openxmlformats.org";

fn goi(phan: &[(&str, String)]) -> Vec<u8> {
    let mut z = zip::ZipWriter::new(Cursor::new(Vec::new()));
    for (t, n) in phan {
        z.start_file(*t, zip::write::SimpleFileOptions::default()).unwrap();
        z.write_all(n.as_bytes()).unwrap();
    }
    z.finish().unwrap().into_inner()
}

fn mo(b: &[u8]) -> BTreeMap<String, String> {
    let mut z = zip::ZipArchive::new(Cursor::new(b)).unwrap();
    (0..z.len())
        .map(|i| {
            let mut f = z.by_index(i).unwrap();
            let mut n = Vec::new();
            f.read_to_end(&mut n).unwrap();
            (f.name().unwrap().to_string(), String::from_utf8_lossy(&n).into_owned())
        })
        .collect()
}

/// File nhỏ nhất: một trang "Kiểm kê" với ruột `trang`, kèm các phần thêm.
pub fn tep(trang: &str, them: &[(&str, String)]) -> Vec<u8> {
    let mut p = vec![
        ("[Content_Types].xml", format!("<?xml version=\"1.0\"?><Types xmlns=\"{NS}/package/2006/content-types\"><Default Extension=\"rels\" ContentType=\"r\"/><Default Extension=\"xml\" ContentType=\"x\"/><Override PartName=\"/xl/workbook.xml\" ContentType=\"w\"/></Types>")),
        ("_rels/.rels", format!("<Relationships xmlns=\"{NS}/package/2006/relationships\"><Relationship Id=\"rId1\" Type=\"{NS}/officeDocument/2006/relationships/officeDocument\" Target=\"xl/workbook.xml\"/></Relationships>")),
        ("xl/workbook.xml", format!("<workbook xmlns=\"{NS}/spreadsheetml/2006/main\" xmlns:r=\"{NS}/officeDocument/2006/relationships\"><sheets><sheet name=\"Kiểm kê &amp; ảnh\" sheetId=\"1\" r:id=\"rId1\"/></sheets></workbook>")),
        ("xl/_rels/workbook.xml.rels", format!("<Relationships xmlns=\"{NS}/package/2006/relationships\"><Relationship Id=\"rId1\" Type=\"{NS}/officeDocument/2006/relationships/worksheet\" Target=\"/xl/worksheets/sheet1.xml\"/><Relationship Id=\"rId2\" Type=\"{NS}/officeDocument/2006/relationships/styles\" Target=\"styles.xml\"/></Relationships>")),
        ("xl/styles.xml", format!("<styleSheet xmlns=\"{NS}/spreadsheetml/2006/main\"><fonts count=\"1\"><font><sz val=\"11\"/><name val=\"Calibri\"/></font></fonts><cellXfs count=\"2\"><xf fontId=\"0\"/><xf fontId=\"0\" borderId=\"1\" applyAlignment=\"1\"><alignment horizontal=\"left\" wrapText=\"1\"/><protection locked=\"0\"/></xf></cellXfs></styleSheet>")),
        ("xl/worksheets/sheet1.xml", trang.to_string()),
        ("xl/vbaProject.bin", "macro nguyên vẹn".to_string()),
    ];
    for (t, n) in them {
        p.retain(|x| x.0 != *t);
        p.push((t, n.clone()));
    }
    goi(&p)
}

pub fn trang(ruot: &str) -> String {
    format!("<?xml version=\"1.0\"?>\n<worksheet xmlns=\"{NS}/spreadsheetml/2006/main\" xmlns:r=\"{NS}/officeDocument/2006/relationships\">{ruot}</worksheet>")
}

pub const TEN2: &str = "Kho";

/// File hai trang: `TEN` với ruột `mot`, `TEN2` với ruột `hai`.
pub fn tep_hai_trang(mot: &str, hai: &str) -> Vec<u8> {
    tep(&trang(mot), &[
        ("xl/workbook.xml", format!("<workbook xmlns=\"{NS}/spreadsheetml/2006/main\" xmlns:r=\"{NS}/officeDocument/2006/relationships\"><sheets><sheet name=\"Kiểm kê &amp; ảnh\" sheetId=\"1\" r:id=\"rId1\"/><sheet name=\"Kho\" sheetId=\"2\" r:id=\"rId5\"/></sheets></workbook>")),
        ("xl/_rels/workbook.xml.rels", format!("<Relationships xmlns=\"{NS}/package/2006/relationships\"><Relationship Id=\"rId1\" Type=\"{NS}/officeDocument/2006/relationships/worksheet\" Target=\"/xl/worksheets/sheet1.xml\"/><Relationship Id=\"rId5\" Type=\"{NS}/officeDocument/2006/relationships/worksheet\" Target=\"worksheets/sheet2.xml\"/><Relationship Id=\"rId2\" Type=\"{NS}/officeDocument/2006/relationships/styles\" Target=\"styles.xml\"/></Relationships>")),
        ("xl/worksheets/sheet2.xml", trang(hai)),
    ])
}

pub const TEN: &str = "Kiểm kê & ảnh";
// Cột B rộng 20 (140 px), dòng 2 cao 60 pt (80 px); cột D ẩn, dòng 9 ẩn; B4:C5 gộp
pub const RUOT: &str = "<sheetFormatPr defaultRowHeight=\"15\" defaultColWidth=\"10\"/><cols><col min=\"2\" max=\"2\" width=\"20\" style=\"1\"/><col min=\"4\" max=\"4\" width=\"9\" hidden=\"1\"/></cols>\
<sheetData><row r=\"2\" spans=\"1:3\" ht=\"60\" customHeight=\"1\"><c r=\"A2\" s=\"1\"><v>1</v></c><c r=\"C2\" s=\"1\" t=\"str\"><f>A2&amp;\"&lt;\"</f><v>1&lt;</v></c></row><row r=\"4\"><c r=\"B4\"/></row><row r=\"9\" hidden=\"1\"/></sheetData><mergeCells count=\"1\"><mergeCell ref=\"B4:C5\"/></mergeCells><pageMargins left=\"1\"/><legacyDrawing r:id=\"rId9\"/>";

fn cac_anh(b: &[u8]) -> Vec<(String, String)> {
    let mut t = Tep::mo(b).unwrap();
    let tr = t.trang(TEN).unwrap();
    t.anh_co(&tr).unwrap().into_iter().map(|a| (ten_o(a.o), a.phan)).collect()
}

fn mot(b: &[u8], o: O, w: u16, h: u16, tc: TuyChon) -> Result<Vec<u8>, String> {
    chen(b, TEN, &[Viec { o, jpeg: &jpeg(w, h) }], tc)
}

fn giua<'a>(s: &'a str, a: &str, b: &str) -> &'a str {
    let i = s.find(a).unwrap_or_else(|| panic!("không thấy {a} trong {s}")) + a.len();
    &s[i..i + s[i..].find(b).unwrap()]
}

#[test]
fn chen_vao_file_chua_co_anh() {
    let b = tep(&trang(RUOT), &[]);
    let m = chen(&b, TEN, &[Viec { o: (1, 1), jpeg: &jpeg(400, 200) }, Viec { o: (6, 0), jpeg: &jpeg(100, 100) }], TuyChon::default()).unwrap();
    assert_eq!(cac_anh(&m), [("B2".to_string(), "xl/media/image1.jpg".to_string()), ("A7".into(), "xl/media/image2.jpg".into())]);
    let (cu, p) = (mo(&b), mo(&m));
    // Macro và các phần khác giữ nguyên
    for k in ["xl/vbaProject.bin", "xl/workbook.xml", "_rels/.rels", "xl/_rels/workbook.xml.rels"] {
        assert_eq!(p[k], cu[k], "{k}");
    }
    let s = &p["xl/worksheets/sheet1.xml"];
    // Khai báo ảnh đứng trước legacyDrawing; công thức, giá trị giữ nguyên
    assert!(s.find("<drawing ").unwrap() < s.find("<legacyDrawing").unwrap() && s.contains("<c r=\"C2\" s=\"1\" t=\"str\"><f>A2&amp;\"&lt;\"</f><v>1&lt;</v></c>"), "{s}");
    // Ô B2 chưa có: thêm giữa A2 và C2, lấy kiểu của cột rồi canh giữa (kiểu mới số 2); A7 chưa có dòng: kiểu 0 → số mới
    assert!(s.contains("</c><c r=\"B2\" s=\"3\"/><c r=\"C2\"") || s.contains("</c><c r=\"B2\" s=\"2\"/><c r=\"C2\""), "{s}");
    assert!(s.contains("</row><row r=\"7\"><c r=\"A7\" s=\"2\"/></row><row r=\"9\""), "{s}");
    let st = &p["xl/styles.xml"];
    assert!(st.contains("<cellXfs count=\"4\">") && st.contains("<xf fontId=\"0\" borderId=\"1\" applyAlignment=\"1\"><alignment wrapText=\"1\" horizontal=\"center\" vertical=\"center\"/><protection locked=\"0\"/></xf>"), "{st}");
    // B2: 140 × 80 px, ảnh 2:1 → 140 × 70, lệch xuống 5 px
    let v = &p["xl/drawings/drawing1.xml"];
    assert_eq!(giua(v, "<xdr:from>", "</xdr:from>"), format!("<xdr:col>1</xdr:col><xdr:colOff>0</xdr:colOff><xdr:row>1</xdr:row><xdr:rowOff>{}</xdr:rowOff>", 5 * 9525));
    assert_eq!(giua(v, "<xdr:ext ", "/>"), format!("cx=\"{}\" cy=\"{}\"", 140 * 9525, 70 * 9525));
    // A7: 70 × 20 px, ảnh vuông → 20 × 20, lệch phải 25 px
    let a7 = &v[v.rfind("<xdr:from>").unwrap()..];
    assert!(a7.contains(&format!("<xdr:colOff>{}</xdr:colOff>", 25 * 9525)) && a7.contains("<xdr:rowOff>0</xdr:rowOff>"), "{a7}");
    let k = &p["[Content_Types].xml"];
    assert!(k.find("Extension=\"jpg\"").unwrap() < k.find("<Override").unwrap() && k.contains("PartName=\"/xl/drawings/drawing1.xml\""), "{k}");
    assert_eq!(zip::ZipArchive::new(Cursor::new(&m[..])).unwrap().by_index(0).unwrap().name().unwrap(), "[Content_Types].xml");

    // Chèn tiếp vào chính file đó: dùng lại bản vẽ, không trùng tên ảnh, không tạo thêm kiểu cho ô đã canh giữa
    let m2 = mot(&m, (2, 0), 50, 50, TuyChon::default()).unwrap();
    assert_eq!(cac_anh(&m2).iter().map(|a| a.1.as_str()).collect::<Vec<_>>(), ["xl/media/image1.jpg", "xl/media/image3.jpg", "xl/media/image2.jpg"]);
    let p2 = mo(&m2);
    assert!(!p2.contains_key("xl/drawings/drawing2.xml") && p2["xl/worksheets/sheet1.xml"].matches("<drawing ").count() == 1);
    assert_eq!(p2["[Content_Types].xml"], *k);
}

#[test]
fn o_da_co_anh() {
    let b = mot(&tep(&trang(RUOT), &[]), (1, 1), 10, 10, TuyChon::default()).unwrap();
    assert_eq!(mot(&b, (1, 1), 20, 10, TuyChon::default()).unwrap_err(), "Ô B2 đã có ảnh.");
    let m = mot(&b, (1, 1), 20, 10, TuyChon { thay: true, cao: None }).unwrap();
    assert_eq!(cac_anh(&m), [("B2".to_string(), "xl/media/image2.jpg".to_string())]);
}

#[test]
fn o_gop_o_an_chieu_cao() {
    let b = tep(&trang(RUOT), &[]);
    // C5 nằm trong B4:C5: ảnh vào ô gộp 210 × 40 px, ở giữa
    let m = mot(&b, (4, 2), 100, 100, TuyChon::default()).unwrap();
    assert_eq!(cac_anh(&m)[0].0, "B4");
    let v = &mo(&m)["xl/drawings/drawing1.xml"];
    assert!(v.contains(&format!("<xdr:col>1</xdr:col><xdr:colOff>{}</xdr:colOff><xdr:row>3</xdr:row><xdr:rowOff>0</xdr:rowOff>", 85 * 9525)), "{v}");
    assert!(chen(&b, TEN, &[Viec { o: (3, 1), jpeg: &jpeg(1, 1) }, Viec { o: (4, 2), jpeg: &jpeg(1, 1) }], TuyChon::default()).unwrap_err().contains("hai ảnh"));
    for o in [(1, 3), (8, 0)] {
        assert!(mot(&b, o, 9, 9, TuyChon::default()).unwrap_err().contains("đang bị ẩn"));
    }
    // Nâng chiều cao: dòng có sẵn viết lại, dòng cao hơn giữ nguyên, dòng chưa có thì thêm
    let m = chen(&b, TEN, &[Viec { o: (1, 0), jpeg: &jpeg(9, 9) }, Viec { o: (5, 0), jpeg: &jpeg(9, 9) }], TuyChon { thay: false, cao: Some(45.0) }).unwrap();
    let s = &mo(&m)["xl/worksheets/sheet1.xml"];
    assert!(s.contains("<row r=\"2\" ht=\"60\" customHeight=\"1\">") && s.contains("<row r=\"6\" ht=\"45\" customHeight=\"1\"><c r=\"A6\""), "{s}");
}

#[test]
fn cac_kieu_viet_xml() {
    // Tiền tố x:, dòng và ô không ghi số, có dấu BOM, sheetData rỗng, không có styles
    let x = |ruot: &str| format!("\u{feff}<x:worksheet xmlns:x=\"{NS}/spreadsheetml/2006/main\">{ruot}</x:worksheet>");
    let b = tep(&x("<x:sheetData><x:row><x:c><x:v>1</x:v></x:c><x:c/></x:row><x:row/></x:sheetData><x:tableParts count=\"0\"/>"), &[]);
    let m = chen(&b, TEN, &[Viec { o: (0, 1), jpeg: &jpeg(5, 5) }, Viec { o: (1, 0), jpeg: &jpeg(5, 5) }], TuyChon::default()).unwrap();
    let s = &mo(&m)["xl/worksheets/sheet1.xml"];
    assert!(s.contains("<x:c s=\"2\"/></x:row><x:row><x:c r=\"A2\" s=\"2\"/></x:row></x:sheetData><x:drawing "), "{s}");
    assert_eq!(cac_anh(&m).len(), 2);
    let b = tep(&x("<x:sheetData/>"), &[]);
    let m = mot(&b, (2, 2), 5, 5, TuyChon { thay: false, cao: Some(30.0) }).unwrap();
    assert!(mo(&m)["xl/worksheets/sheet1.xml"].contains("<x:sheetData><x:row r=\"3\" ht=\"30\" customHeight=\"1\"><x:c r=\"C3\" s=\"2\"/></x:row></x:sheetData><x:drawing "));
}

#[test]
fn file_google_luu() {
    let wb = format!("<workbook xmlns=\"{NS}/spreadsheetml/2006/main\" xmlns:r=\"{NS}/officeDocument/2006/relationships\"><sheets><sheet name=\"Kiểm kê &amp; ảnh\" sheetId=\"1\" r:id=\"rId1\"/></sheets><extLst><ext uri=\"GoogleSheetsCustomDataVersion2\"><go:sheetsCustomData xmlns:go=\"http://customooxmlschemas.google.com/\" r:id=\"rId7\"/></ext></extLst></workbook>");
    let rel = format!("<Relationships xmlns=\"{NS}/package/2006/relationships\"><Relationship Id=\"rId1\" Type=\"{NS}/officeDocument/2006/relationships/worksheet\" Target=\"worksheets/sheet1.xml\"/><Relationship Id=\"rId7\" Type=\"http://customschemas.google.com/relationships/workbookmetadata\" Target=\"metadata\"/></Relationships>");
    let b = tep(&trang(RUOT), &[("xl/workbook.xml", wb), ("xl/_rels/workbook.xml.rels", rel), ("xl/metadata", "nhị phân".into())]);
    let p = mo(&mot(&b, (1, 1), 9, 9, TuyChon::default()).unwrap());
    assert!(!p.contains_key("xl/metadata") && !p["xl/workbook.xml"].contains("extLst") && p["xl/workbook.xml"].contains("<sheet name") && !p["xl/_rels/workbook.xml.rels"].contains("rId7"));
}

#[test]
fn anh_dat_trong_o_bang_excel() {
    let r = format!("{NS}/officeDocument/2006/relationships");
    let ms = "http://schemas.microsoft.com/office";
    let rel = format!("<Relationships xmlns=\"{NS}/package/2006/relationships\"><Relationship Id=\"rId1\" Type=\"{r}/worksheet\" Target=\"worksheets/sheet1.xml\"/><Relationship Id=\"a\" Type=\"{r}/sheetMetadata\" Target=\"metadata.xml\"/><Relationship Id=\"b\" Type=\"{ms}/2017/06/relationships/rdRichValue\" Target=\"richData/rdrichvalue.xml\"/><Relationship Id=\"c\" Type=\"{ms}/2017/06/relationships/rdRichValueStructure\" Target=\"richData/rdrichvaluestructure.xml\"/><Relationship Id=\"d\" Type=\"{ms}/2022/10/relationships/richValueRel\" Target=\"richData/richValueRel.xml\"/></Relationships>");
    let b = tep(
        &trang("<sheetData><row r=\"1\"><c r=\"A1\" t=\"e\" vm=\"1\"><v>#VALUE!</v></c><c r=\"B1\" t=\"e\" vm=\"2\"><v>#VALUE!</v></c></row></sheetData>"),
        &[
            ("xl/_rels/workbook.xml.rels", rel),
            ("xl/metadata.xml", "<metadata><metadataTypes count=\"1\"><metadataType name=\"XLRICHVALUE\"/></metadataTypes><futureMetadata name=\"XLRICHVALUE\" count=\"2\"><bk><extLst><ext><xlrd:rvb xmlns:xlrd=\"u\" i=\"0\"/></ext></extLst></bk><bk><extLst><ext><xlrd:rvb xmlns:xlrd=\"u\" i=\"1\"/></ext></extLst></bk></futureMetadata><valueMetadata count=\"2\"><bk><rc t=\"1\" v=\"0\"/></bk><bk><rc t=\"1\" v=\"1\"/></bk></valueMetadata></metadata>".into()),
            ("xl/richData/rdrichvalue.xml", "<rvData><rv s=\"0\"><v>1</v><v>5</v></rv><rv s=\"0\"><v>0</v><v>5</v></rv></rvData>".into()),
            ("xl/richData/rdrichvaluestructure.xml", "<rvStructures><s t=\"_localImage\"><k n=\"_rvRel:LocalImageIdentifier\" t=\"i\"/><k n=\"CalcOrigin\" t=\"i\"/></s></rvStructures>".into()),
            ("xl/richData/richValueRel.xml", format!("<richValueRels xmlns:r=\"{r}\"><rel r:id=\"rId1\"/><rel r:id=\"rId2\"/></richValueRels>")),
            ("xl/richData/_rels/richValueRel.xml.rels", format!("<Relationships><Relationship Id=\"rId1\" Type=\"{r}/image\" Target=\"../media/image1.png\"/><Relationship Id=\"rId2\" Type=\"{r}/image\" Target=\"../media/image2.png\"/></Relationships>")),
            ("xl/media/image1.png", "1".into()),
            ("xl/media/image2.png", "2".into()),
        ],
    );
    assert_eq!(cac_anh(&b), [("A1".to_string(), "xl/media/image2.png".to_string()), ("B1".into(), "xl/media/image1.png".into())]);
    assert!(mot(&b, (0, 0), 9, 9, TuyChon { thay: true, cao: None }).unwrap_err().contains("bằng Excel"));
    assert!(mot(&b, (3, 0), 9, 9, TuyChon::default()).is_ok());
}

#[test]
fn file_khong_dung() {
    for (b, chu) in [(b"PK rac".to_vec(), "hỏng"), (vec![0xD0, 0xCF, 0x11, 0xE0, 0, 0], "mật khẩu"), (goi(&[("mimetype", "x".into())]), "Chỉ nhận"), (vec![], "hỏng")] {
        assert!(Tep::mo(&b).err().unwrap().contains(chu));
    }
    let b = tep(&trang(RUOT), &[]);
    assert!(chen(&b, "Trang khác", &[], TuyChon::default()).unwrap_err().contains("Không thấy trang"));
    assert!(chen(&b, TEN, &[], TuyChon::default()).is_err());
    assert!(chen(&b, TEN, &[Viec { o: (1, 1), jpeg: b"khong phai anh" }], TuyChon::default()).unwrap_err().contains("không đọc được"));
    assert!(mot(&tep("<worksheet><sheetData>", &[]), (0, 0), 1, 1, TuyChon::default()).is_err());
    assert_eq!([doc_o("C5"), doc_o("$AA$10"), doc_o("5"), doc_o("A0"), doc_o("XFE1")], [Some((4, 2)), Some((9, 26)), None, None, None]);
}

/// `CHEN_ANH_PHAN=1/4`: chỉ làm một phần tư số file, để chạy nhiều phần cùng lúc.
fn phan_viec(ds: Vec<std::path::PathBuf>) -> Vec<std::path::PathBuf> {
    let (k, n) = std::env::var("CHEN_ANH_PHAN").ok().and_then(|s| s.split_once('/').and_then(|(k, n)| Some((k.parse().ok()?, n.parse().ok()?)))).unwrap_or((0usize, 1usize));
    ds.into_iter().enumerate().filter(|(i, _)| i % n == k).map(|x| x.1).collect()
}

/// Chạy trên nhiều file thật: `CHEN_ANH_MAU=<thư mục> CHEN_ANH_RA=<thư mục> CHEN_ANH_JPG=<ảnh>`; không đặt thì bỏ qua.
#[test]
fn nhieu_file() {
    let (Ok(vao), Ok(ra), Ok(j)) = (std::env::var("CHEN_ANH_MAU"), std::env::var("CHEN_ANH_RA"), std::env::var("CHEN_ANH_JPG")) else { return };
    let j = std::fs::read(j).unwrap();
    let mut ds: Vec<_> = std::fs::read_dir(vao).unwrap().map(|x| x.unwrap().path()).collect();
    ds.sort();
    for p in phan_viec(ds) {
        let ten = p.file_name().unwrap().to_string_lossy().into_owned();
        let b = std::fs::read(&p).unwrap();
        let kq = (|| {
            let mut t = Tep::mo(&b)?;
            let trang = t.cac_trang()?;
            let co = t.anh_co(&trang[0])?;
            // Ba ô: đầu, giữa, một ô xa chưa có dòng
            // `dang-o*`: mỗi ô có chữ "x" là một dạng ô khác nhau
            let dich: Vec<O> = if ten.starts_with("dang-o") { vec![(1, 0), (1, 1), (1, 2), (1, 3), (3, 0), (5, 0), (5, 3), (9, 1), (10, 5)] } else { vec![(1, 1), (3, 2), (60, 4)] };
            let mut o: Vec<O> = t.xem_o(&trang[0], &dich)?.into_iter().filter(|(o, an)| !an && !co.iter().any(|c| c.o == *o)).map(|x| x.0).collect();
            o.sort();
            o.dedup();
            let viec: Vec<Viec> = o.into_iter().map(|o| Viec { o, jpeg: &j }).collect();
            if viec.is_empty() {
                return Ok(co.len());
            }
            let m = chen(&b, &trang[0].ten, &viec, TuyChon { thay: false, cao: (!ten.starts_with("dang-o")).then_some(60.0) })?;
            let mut t2 = Tep::mo(&m)?;
            let tr = t2.trang(&trang[0].ten)?;
            let co2 = t2.anh_co(&tr)?;
            if let Some(v) = viec.iter().find(|v| !co2.iter().any(|c| c.o == v.o)) {
                return Err(format!("ảnh không đọc lại được ở ô {}", ten_o(v.o)));
            }
            let sau = co2.len();
            if sau != co.len() + viec.len() {
                return Err(format!("đếm ảnh sai: {} -> {sau}", co.len()));
            }
            super::viec::soat(&b, &m, &trang[0].ten, &viec, true, &[])?;
            println!("O\t{ten}\t{}", viec.iter().map(|v| ten_o(v.o)).collect::<Vec<_>>().join(","));
            std::fs::write(format!("{ra}/{ten}"), &m).unwrap();
            Ok::<_, String>(co.len())
        })();
        println!("{}\t{ten}\t{}", if kq.is_ok() { "OK" } else { "LOI" }, kq.map_or_else(|e| e, |n| format!("{n} ảnh sẵn")));
    }
}

/// Ghép theo mã trên file thật: mỗi dòng một ảnh khác nhau, đặt tên theo mã. In ra để bộ soát ngoài đọc lại bằng thư viện khác.
#[test]
fn nhieu_file_ghep_ma() {
    use crate::tool::ghep_anh::*;
    let (Ok(vao), Ok(ra)) = (std::env::var("CHEN_ANH_MAU"), std::env::var("CHEN_ANH_RA")) else { return };
    std::fs::create_dir_all(format!("{ra}/ma")).unwrap();
    let mut ds: Vec<_> = std::fs::read_dir(vao).unwrap().map(|x| x.unwrap().path()).collect();
    ds.sort();
    for p in phan_viec(ds) {
        let ten = p.file_name().unwrap().to_string_lossy().into_owned();
        let goc = std::fs::read(&p).unwrap();
        let kq = (|| {
            let trang = Tep::mo(&goc)?.cac_trang()?;
            let mut n = 0;
            for (k, tr) in trang.iter().enumerate().take(4) {
                let Ok(b) = super::viec::doc_bang(goc.clone(), &tr.ten) else { continue };
                // Cột có nhiều mã khác nhau nhất
                let rong = b.dong.iter().map(Vec::len).max().unwrap_or(0);
                let ma = |c: usize| {
                    let mut v: Vec<(usize, &str)> = (b.tieu_de + 1..b.dong.len()).filter_map(|d| Some((d, b.dong[d].get(c)?.trim()))).filter(|x| x.1.chars().filter(|c| c.is_alphanumeric()).count() >= 2).collect();
                    v.retain(|x| b.dong.iter().skip(b.tieu_de + 1).filter(|r| r.get(c).is_some_and(|s| s.trim() == x.1)).count() == 1);
                    v.truncate(120);
                    v
                };
                let Some(c) = (0..rong).max_by_key(|c| (ma(*c).len(), rong - c)) else { continue };
                let ma = ma(c);
                // Đảo thứ tự ảnh: ghép phải dựa vào mã, không dựa vào thứ tự
                let anh: Vec<(usize, Anh, Vec<u8>)> = ma.iter().enumerate().rev().map(|(i, (d, s))| (*d, Anh { ten: format!("{s}.jpg"), luc: None }, jpeg(100 + i as u16, 77))).collect();
                let ds: Vec<Anh> = anh.iter().map(|a| Anh { ten: a.1.ten.clone(), luc: None }).collect();
                let cot = rong.min(70); // cột trống kế bên
                let chon = ChonGhep { cach: Cach::CanCu, id: Some(c), ten: None, ngay: None, gio: None, lech_phut: 0, thu_tu: ThuTu::Ten, thay: false };
                let kh = ke_hoach(&b, b.tieu_de, cot, &ds, &vec![None; ds.len()], &chon);
                let viec: Vec<Viec> = kh.iter().zip(&anh).filter_map(|(k, a)| Some(Viec { o: (*k.as_ref().ok()?, cot as u32), jpeg: &a.2 })).collect();
                // Mã trùng nhau hay không rõ thì được phép bỏ, không được chèn sai
                if let Some((k, a)) = kh.iter().zip(&anh).find(|(k, a)| k.as_ref().is_ok_and(|k| *k as usize != a.0)) {
                    return Err(format!("{}: ảnh {} vào dòng {k:?}, đúng là {}", tr.ten, a.1.ten, a.0));
                }
                if viec.is_empty() {
                    continue;
                }
                let m = chen(&goc, &tr.ten, &viec, TuyChon::default())?;
                super::viec::soat(&goc, &m, &tr.ten, &viec, false, &[])?;
                std::fs::write(format!("{ra}/ma/{k}_{ten}"), &m).unwrap();
                n += viec.len();
                for (k2, a) in kh.iter().zip(&anh) {
                    if k2.is_ok() {
                        println!("M\t{k}_{ten}\t{}\t{}\t{c}\t{cot}\t{}\t{}", tr.ten.escape_default(), b.tieu_de, 100 + ma.iter().position(|x| x.0 == a.0).unwrap(), a.1.ten.trim_end_matches(".jpg").escape_default());
                    }
                }
                println!("B\t{k}_{ten}\t{}\t{}", tr.ten.escape_default(), b.dong.iter().enumerate().flat_map(|(r, d)| d.iter().enumerate().filter(|x| !x.1.trim().is_empty()).map(move |x| format!("{r},{}", x.0))).collect::<Vec<_>>().join(" "));
            }
            Ok::<_, String>(n)
        })();
        match kq {
            Ok(n) => println!("OKM\t{ten}\t{n}"),
            Err(e) => println!("LOIM\t{ten}\t{e}"),
        }
    }
}

#[test]
fn soat_bat_duoc_sai() {
    use super::viec::soat;
    let g = tep(&trang(RUOT), &[]);
    let (j1, j2) = (jpeg(9, 9), jpeg(8, 8));
    let v = |o, jpeg| Viec { o, jpeg };
    let m = chen(&g, TEN, &[v((1, 1), &j1), v((2, 0), &j2)], TuyChon::default()).unwrap();
    assert!(soat(&g, &m, TEN, &[v((1, 1), &j1), v((2, 0), &j2)], false, &[]).is_ok());
    // Hai ảnh đổi chỗ, sai ô, thừa ảnh
    assert!(soat(&g, &m, TEN, &[v((1, 1), &j2), v((2, 0), &j1)], false, &[]).unwrap_err().contains("ô B2"));
    assert!(soat(&g, &m, TEN, &[v((1, 1), &j1), v((3, 0), &j2)], false, &[]).is_err());
    assert!(soat(&g, &m, TEN, &[v((1, 1), &j1)], false, &[]).unwrap_err().contains("ảnh cũ"));
    // Dữ liệu ô đổi, công thức đổi
    for (cu, moi, o) in [("<v>1</v></c><c r=\"C2\"", "<v>2</v></c><c r=\"C2\"", "A2"), ("<f>A2&amp;", "<f>A3&amp;", "C2")] {
        let h = tep(&trang(&RUOT.replacen(cu, moi, 1)), &[]);
        let m = chen(&h, TEN, &[v((1, 1), &j1)], TuyChon::default()).unwrap();
        assert!(soat(&g, &m, TEN, &[v((1, 1), &j1)], false, &[]).unwrap_err().contains(&format!("dữ liệu ô {o}")));
    }
}


/// Ảnh trôi giữa hai dòng: không được nhận là của dòng nào (ảnh sai thiết bị).
#[test]
fn anh_nam_vat_hai_dong() {
    let px = |n: i64| n * 9525;
    // Mỗi dòng cao 60 pt = 80 px. (dòng, lệch, cao ảnh) → vắt hay không
    let ca = [(1, 0, 80, false), (1, 5, 80, false), (1, 20, 80, false), (1, 40, 80, true), (1, 50, 80, true), (1, 0, 200, false), (1, 70, 80, false)];
    let dong: String = (1..=9).map(|r| format!("<row r=\"{r}\" ht=\"60\" customHeight=\"1\"/>")).collect();
    for (d, lech, cao, vat) in ca {
        let ve = format!("<xdr:wsDr xmlns:xdr=\"x\" xmlns:a=\"a\" xmlns:r=\"r\"><xdr:oneCellAnchor><xdr:from><xdr:col>1</xdr:col><xdr:colOff>0</xdr:colOff><xdr:row>{d}</xdr:row><xdr:rowOff>{}</xdr:rowOff></xdr:from><xdr:ext cx=\"{}\" cy=\"{}\"/><xdr:pic><xdr:blipFill><a:blip r:embed=\"rId1\"/></xdr:blipFill></xdr:pic></xdr:oneCellAnchor></xdr:wsDr>", px(lech), px(50), px(cao));
        let qh = |loai: &str, t: &str| format!("<Relationships xmlns=\"{NS}/package/2006/relationships\"><Relationship Id=\"rId1\" Type=\"{NS}/officeDocument/2006/relationships/{loai}\" Target=\"{t}\"/></Relationships>");
        let b = tep(
            &trang(&format!("<sheetData>{dong}</sheetData><drawing r:id=\"rId1\"/>")),
            &[("xl/worksheets/_rels/sheet1.xml.rels", qh("drawing", "../drawings/drawing1.xml")), ("xl/drawings/drawing1.xml", ve), ("xl/drawings/_rels/drawing1.xml.rels", qh("image", "../media/image1.png")), ("xl/media/image1.png", "1".into())],
        );
        let mut t = Tep::mo(&b).unwrap();
        let tr = t.trang(TEN).unwrap();
        let a = t.anh_co(&tr).unwrap();
        assert_eq!((a.len(), a[0].vat), (1, vat), "lệch {lech} px, cao {cao} px: ô {}", ten_o(a[0].o));
    }
}

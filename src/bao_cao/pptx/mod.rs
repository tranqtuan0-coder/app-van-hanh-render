//! Ghi file PowerPoint (.pptx) từ các slide đã xếp hình. Biểu đồ, bảng là đối tượng thật của PowerPoint nên sửa được sau khi tải.
//! Mỗi cặp (hình nền, tiêu đề) khác nhau là một bố cục (layout); tiêu đề, dòng phụ, số trang là ô có sẵn của bố cục.

mod bieu_do;
mod hinh;

use std::fmt::Write as _;
use std::io::Write as _;

use super::ve::hinh::{Chu, Hinh, Trang, VaiTro};
use hinh::{emu, thoat, Ve};

const NS: &str = r#"xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main" xmlns:r="http://schemas.openxmlformats.org/officeDocument/2006/relationships" xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main""#;
const DAU: &str = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>"#;
const LOAI_REL: &str = "http://schemas.openxmlformats.org/officeDocument/2006/relationships";

fn rels(ds: &[(String, &str, String)]) -> String {
    let r: String = ds.iter().map(|(id, loai, toi)| format!(r#"<Relationship Id="{id}" Type="{LOAI_REL}/{loai}" Target="{toi}"/>"#)).collect();
    format!(r#"{DAU}<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships">{r}</Relationships>"#)
}

fn cay(hinh: &str) -> String {
    format!(r#"<p:spTree><p:nvGrpSpPr><p:cNvPr id="1" name=""/><p:cNvGrpSpPr/><p:nvPr/></p:nvGrpSpPr><p:grpSpPr><a:xfrm><a:off x="0" y="0"/><a:ext cx="0" cy="0"/><a:chOff x="0" y="0"/><a:chExt cx="0" cy="0"/></a:xfrm></p:grpSpPr>{hinh}</p:spTree>"#)
}

fn nen(mau: &str) -> String {
    format!(r#"<p:bg><p:bgPr><a:solidFill><a:srgbClr val="{mau}"/></a:solidFill><a:effectLst/></p:bgPr></p:bg>"#)
}

/// Khuôn của trang ghi chú: hình slide ở trên, chữ ghi chú ở dưới.
fn khuon_ghi_chu() -> String {
    let o = |id: u32, ten: &str, ph: &str, khoa: &str, x: i64, y: i64, w: i64, h: i64, them: &str| {
        format!(r#"<p:sp><p:nvSpPr><p:cNvPr id="{id}" name="{ten}"/><p:cNvSpPr><a:spLocks noGrp="1"{khoa}/></p:cNvSpPr><p:nvPr><p:ph {ph}/></p:nvPr></p:nvSpPr><p:spPr><a:xfrm><a:off x="{x}" y="{y}"/><a:ext cx="{w}" cy="{h}"/></a:xfrm><a:prstGeom prst="rect"><a:avLst/></a:prstGeom></p:spPr>{them}</p:sp>"#)
    };
    let hinh = o(2, "Hình slide", r#"type="sldImg" idx="2""#, r#" noRot="1" noChangeAspect="1""#, 685800, 1143000, 5486400, 3086100, "");
    let chu = o(3, "Ghi chú", r#"type="body" sz="quarter" idx="3""#, "", 685800, 4400550, 5486400, 3600450, r#"<p:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:rPr lang="vi-VN"/><a:t>Ghi chú</a:t></a:r></a:p></p:txBody>"#);
    format!(
        r#"{DAU}<p:notesMaster {NS}><p:cSld>{}{}</p:cSld><p:clrMap bg1="lt1" tx1="dk1" bg2="lt2" tx2="dk2" accent1="accent1" accent2="accent2" accent3="accent3" accent4="accent4" accent5="accent5" accent6="accent6" hlink="hlink" folHlink="folHlink"/><p:notesStyle><a:lvl1pPr marL="0" algn="l"><a:defRPr sz="1200"><a:solidFill><a:schemeClr val="tx1"/></a:solidFill><a:latin typeface="+mn-lt"/></a:defRPr></a:lvl1pPr></p:notesStyle></p:notesMaster>"#,
        nen("FFFFFF"),
        cay(&(hinh + &chu))
    )
}

fn trang_ghi_chu(chu: &str) -> String {
    let doan: String = chu.lines().map(|l| if l.trim().is_empty() { "<a:p/>".to_string() } else { format!(r#"<a:p><a:r><a:rPr lang="vi-VN" dirty="0"/><a:t>{}</a:t></a:r></a:p>"#, thoat(l)) }).collect();
    let hinh = r#"<p:sp><p:nvSpPr><p:cNvPr id="2" name="Hình slide"/><p:cNvSpPr><a:spLocks noGrp="1" noRot="1" noChangeAspect="1"/></p:cNvSpPr><p:nvPr><p:ph type="sldImg"/></p:nvPr></p:nvSpPr><p:spPr/></p:sp>"#;
    let chu = format!(r#"<p:sp><p:nvSpPr><p:cNvPr id="3" name="Ghi chú"/><p:cNvSpPr><a:spLocks noGrp="1"/></p:cNvSpPr><p:nvPr><p:ph type="body" idx="1"/></p:nvPr></p:nvSpPr><p:spPr/><p:txBody><a:bodyPr/><a:lstStyle/>{doan}</p:txBody></p:sp>"#);
    format!(r#"{DAU}<p:notes {NS}><p:cSld>{}</p:cSld><p:clrMapOvr><a:masterClrMapping/></p:clrMapOvr></p:notes>"#, cay(&(hinh.to_string() + &chu)))
}

fn chu_de() -> String {
    let m = |t: &str, v: &str| format!(r#"<a:{t}><a:srgbClr val="{v}"/></a:{t}>"#);
    let mau: String = [("dk1", "16202A"), ("lt1", "FFFFFF"), ("dk2", "44546A"), ("lt2", "E7E6E6"), ("accent1", "0F5F63"), ("accent2", "E0A526"), ("accent3", "8CC0BE"), ("accent4", "D3E7E6"), ("accent5", "083A3D"), ("accent6", "7C62D0"), ("hlink", "1F4E8C"), ("folHlink", "54398A")].iter().map(|(t, v)| m(t, v)).collect();
    let phong = |t: &str| format!(r#"<a:{t}><a:latin typeface="Arial"/><a:ea typeface=""/><a:cs typeface=""/></a:{t}>"#);
    let nen = r#"<a:solidFill><a:schemeClr val="phClr"/></a:solidFill>"#;
    let net = |w: u32| format!(r#"<a:ln w="{w}">{nen}<a:prstDash val="solid"/></a:ln>"#);
    let hu = "<a:effectStyle><a:effectLst/></a:effectStyle>".repeat(3);
    format!(
        r#"{DAU}<a:theme xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main" name="Bao cao"><a:themeElements><a:clrScheme name="Bao cao">{mau}</a:clrScheme><a:fontScheme name="Bao cao">{}{}</a:fontScheme><a:fmtScheme name="Bao cao"><a:fillStyleLst>{}</a:fillStyleLst><a:lnStyleLst>{}{}{}</a:lnStyleLst><a:effectStyleLst>{hu}</a:effectStyleLst><a:bgFillStyleLst>{}</a:bgFillStyleLst></a:fmtScheme></a:themeElements></a:theme>"#,
        phong("majorFont"),
        phong("minorFont"),
        nen.repeat(3),
        net(6350),
        net(12700),
        net(19050),
        nen.repeat(3)
    )
}

fn la_o_san(h: &Hinh) -> Option<&Chu> {
    match h {
        Hinh::Chu(c) if c.vai != VaiTro::Thuong => Some(c),
        _ => None,
    }
}

/// Ảnh theo id: nội dung, đuôi file (`jpeg`, `png`).
pub type CacAnh = std::collections::HashMap<String, (Vec<u8>, &'static str)>;

/// Ghi cả báo cáo. `ten` = tiêu đề trong thuộc tính file. Ảnh không có trong `anh` thì để trống chỗ đó.
pub fn ghi(ten: &str, trang: &[Trang], anh: &CacAnh, luc_iso: &str) -> Result<Vec<u8>, String> {
    let loi = |e: &dyn std::fmt::Display| {
        tracing::error!("ghi file PowerPoint: {e}");
        "Không tạo được file PowerPoint.".to_string()
    };
    let mut tep: Vec<(String, Vec<u8>)> = Vec::new();
    let mut them = |ten: String, nd: String| tep.push((ten, nd.into_bytes()));

    // Bố cục: trang giống nhau nền, hình nền và ô có sẵn thì dùng chung
    let mut bo_cuc: Vec<(String, bool)> = Vec::new();
    let mut cua_trang = Vec::new();
    for t in trang {
        let mut v = Ve::default();
        let mut x = v.cac_hinh(&t.bo_cuc);
        for c in t.hinh.iter().filter_map(la_o_san) {
            x += &v.o_san(c, true);
        }
        let nd = format!(r#"<p:cSld name="{}">{}{}</p:cSld>"#, if t.bia { "Bìa" } else { "Nội dung" }, nen(&t.nen), cay(&x));
        let i = bo_cuc.iter().position(|b| b.0 == nd).unwrap_or_else(|| {
            bo_cuc.push((nd, t.bia));
            bo_cuc.len() - 1
        });
        cua_trang.push(i + 1);
    }

    let mut so_bd = 0usize;
    let mut bang_do = Vec::new();
    let mut da_anh: Vec<&str> = Vec::new();
    for (i, t) in trang.iter().enumerate() {
        let mut v = Ve::default();
        let mut x = String::new();
        let mut r = vec![("rId1".to_string(), "slideLayout", format!("../slideLayouts/slideLayout{}.xml", cua_trang[i]))];
        for h in &t.hinh {
            x += &match h {
                Hinh::BieuDo(b) => {
                    so_bd += 1;
                    bang_do.push(b);
                    let id = format!("rId{}", r.len() + 1);
                    r.push((id.clone(), "chart", format!("../charts/chart{so_bd}.xml")));
                    v.khung_bieu_do(b, &id)
                }
                Hinh::Anh(a) => match anh.get(&a.id) {
                    Some((_, duoi)) => {
                        let i = da_anh.iter().position(|x| *x == a.id).unwrap_or_else(|| {
                            da_anh.push(&a.id);
                            da_anh.len() - 1
                        });
                        let id = format!("rId{}", r.len() + 1);
                        r.push((id.clone(), "image", format!("../media/image{}.{duoi}", i + 1)));
                        v.anh(a, &id)
                    }
                    None => String::new(),
                },
                h => match la_o_san(h) {
                    Some(c) => v.o_san(c, false),
                    None => v.mot_hinh(h),
                },
            };
        }
        if !t.ghi_chu.is_empty() {
            r.push((format!("rId{}", r.len() + 1), "notesSlide", format!("../notesSlides/notesSlide{}.xml", i + 1)));
            them(format!("ppt/notesSlides/notesSlide{}.xml", i + 1), trang_ghi_chu(&t.ghi_chu));
            them(format!("ppt/notesSlides/_rels/notesSlide{}.xml.rels", i + 1), rels(&[("rId1".into(), "notesMaster", "../notesMasters/notesMaster1.xml".into()), ("rId2".into(), "slide", format!("../slides/slide{}.xml", i + 1))]));
        }
        let an = if t.an { r#" show="0""# } else { "" };
        them(format!("ppt/slides/slide{}.xml", i + 1), format!(r#"{DAU}<p:sld {NS}{an}><p:cSld>{}</p:cSld><p:clrMapOvr><a:masterClrMapping/></p:clrMapOvr></p:sld>"#, cay(&x)));
        them(format!("ppt/slides/_rels/slide{}.xml.rels", i + 1), rels(&r));
    }

    for (i, (nd, bia)) in bo_cuc.iter().enumerate() {
        let loai = if *bia { "title" } else { "titleOnly" };
        them(format!("ppt/slideLayouts/slideLayout{}.xml", i + 1), format!(r#"{DAU}<p:sldLayout {NS} type="{loai}" preserve="1">{nd}<p:clrMapOvr><a:masterClrMapping/></p:clrMapOvr></p:sldLayout>"#));
        them(format!("ppt/slideLayouts/_rels/slideLayout{}.xml.rels", i + 1), rels(&[("rId1".into(), "slideMaster", "../slideMasters/slideMaster1.xml".into())]));
    }

    let n = bo_cuc.len();
    let mut ds = String::new();
    for i in 0..n {
        let _ = write!(ds, r#"<p:sldLayoutId id="{}" r:id="rId{}"/>"#, 2147483649u32 + i as u32, i + 1);
    }
    let cap = |co: u32, dam: u8| {
        (1..=9).map(|i| format!(r#"<a:lvl{i}pPr marL="0" indent="0" algn="l"><a:buNone/><a:defRPr sz="{co}" b="{dam}"><a:solidFill><a:schemeClr val="tx1"/></a:solidFill><a:latin typeface="+mn-lt"/></a:defRPr></a:lvl{i}pPr>"#)).collect::<String>()
    };
    let td = r#"<a:lvl1pPr algn="l"><a:buNone/><a:defRPr sz="3000" b="1"><a:solidFill><a:schemeClr val="tx1"/></a:solidFill><a:latin typeface="+mj-lt"/></a:defRPr></a:lvl1pPr>"#;
    let o_chu = |id: u32, ten: &str, ph: &str, y: f64, h: f64| {
        format!(
            r#"<p:sp><p:nvSpPr><p:cNvPr id="{id}" name="{ten}"/><p:cNvSpPr><a:spLocks noGrp="1"/></p:cNvSpPr><p:nvPr><p:ph {ph}/></p:nvPr></p:nvSpPr><p:spPr><a:xfrm><a:off x="{}" y="{}"/><a:ext cx="{}" cy="{}"/></a:xfrm><a:prstGeom prst="rect"><a:avLst/></a:prstGeom></p:spPr><p:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:rPr lang="vi-VN"/><a:t>{ten}</a:t></a:r></a:p></p:txBody></p:sp>"#,
            emu(0.6),
            emu(y),
            emu(12.1),
            emu(h)
        )
    };
    let chinh = o_chu(2, "Tiêu đề", r#"type="title""#, 0.4, 0.9) + &o_chu(3, "Nội dung", r#"type="body" idx="1""#, 1.6, 5.0);
    them(
        "ppt/slideMasters/slideMaster1.xml".into(),
        format!(
            r#"{DAU}<p:sldMaster {NS}><p:cSld>{}{}</p:cSld><p:clrMap bg1="lt1" tx1="dk1" bg2="lt2" tx2="dk2" accent1="accent1" accent2="accent2" accent3="accent3" accent4="accent4" accent5="accent5" accent6="accent6" hlink="hlink" folHlink="folHlink"/><p:sldLayoutIdLst>{ds}</p:sldLayoutIdLst><p:txStyles><p:titleStyle>{td}</p:titleStyle><p:bodyStyle>{}</p:bodyStyle><p:otherStyle>{}</p:otherStyle></p:txStyles></p:sldMaster>"#,
            nen("FFFFFF"),
            cay(&chinh),
            cap(1600, 0),
            cap(1400, 0)
        ),
    );
    let mut r: Vec<_> = (1..=n).map(|i| (format!("rId{i}"), "slideLayout", format!("../slideLayouts/slideLayout{i}.xml"))).collect();
    r.push((format!("rId{}", n + 1), "theme", "../theme/theme1.xml".into()));
    them("ppt/slideMasters/_rels/slideMaster1.xml.rels".into(), rels(&r));
    them("ppt/theme/theme1.xml".into(), chu_de());

    let so = trang.len();
    let co_ghi_chu = trang.iter().any(|t| !t.ghi_chu.is_empty());
    let khai_ghi_chu = if co_ghi_chu { format!(r#"<p:notesMasterIdLst><p:notesMasterId r:id="rId{}"/></p:notesMasterIdLst>"#, so + 3) } else { String::new() };
    if co_ghi_chu {
        them("ppt/notesMasters/notesMaster1.xml".into(), khuon_ghi_chu());
        them("ppt/notesMasters/_rels/notesMaster1.xml.rels".into(), rels(&[("rId1".into(), "theme", "../theme/theme2.xml".into())]));
        them("ppt/theme/theme2.xml".into(), chu_de());
    }
    let ids: String = (0..so).map(|i| format!(r#"<p:sldId id="{}" r:id="rId{}"/>"#, 256 + i, i + 2)).collect();
    them(
        "ppt/presentation.xml".into(),
        format!(r#"{DAU}<p:presentation {NS} saveSubsetFonts="1"><p:sldMasterIdLst><p:sldMasterId id="2147483648" r:id="rId1"/></p:sldMasterIdLst>{khai_ghi_chu}<p:sldIdLst>{ids}</p:sldIdLst><p:sldSz cx="12192000" cy="6858000"/><p:notesSz cx="6858000" cy="9144000"/></p:presentation>"#),
    );
    let mut r = vec![("rId1".to_string(), "slideMaster", "slideMasters/slideMaster1.xml".to_string())];
    r.extend((1..=so).map(|i| (format!("rId{}", i + 1), "slide", format!("slides/slide{i}.xml"))));
    r.push((format!("rId{}", so + 2), "theme", "theme/theme1.xml".into()));
    if co_ghi_chu {
        r.push((format!("rId{}", so + 3), "notesMaster", "notesMasters/notesMaster1.xml".into()));
    }
    them("ppt/_rels/presentation.xml.rels".into(), rels(&r));

    them(
        "docProps/core.xml".into(),
        format!(
            r#"{DAU}<cp:coreProperties xmlns:cp="http://schemas.openxmlformats.org/package/2006/metadata/core-properties" xmlns:dc="http://purl.org/dc/elements/1.1/" xmlns:dcterms="http://purl.org/dc/terms/" xmlns:xsi="http://www.w3.org/2001/XMLSchema-instance"><dc:title>{}</dc:title><dcterms:created xsi:type="dcterms:W3CDTF">{luc_iso}</dcterms:created><dcterms:modified xsi:type="dcterms:W3CDTF">{luc_iso}</dcterms:modified></cp:coreProperties>"#,
            thoat(ten)
        ),
    );
    them("docProps/app.xml".into(), format!(r#"{DAU}<Properties xmlns="http://schemas.openxmlformats.org/officeDocument/2006/extended-properties"><Application>Microsoft Office PowerPoint</Application><Slides>{so}</Slides></Properties>"#));
    them(
        "_rels/.rels".into(),
        format!(
            r#"{DAU}<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships"><Relationship Id="rId1" Type="{LOAI_REL}/officeDocument" Target="ppt/presentation.xml"/><Relationship Id="rId2" Type="http://schemas.openxmlformats.org/package/2006/relationships/metadata/core-properties" Target="docProps/core.xml"/><Relationship Id="rId3" Type="{LOAI_REL}/extended-properties" Target="docProps/app.xml"/></Relationships>"#
        ),
    );

    let mut loai = String::from(r#"<Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/><Default Extension="xml" ContentType="application/xml"/><Default Extension="jpeg" ContentType="image/jpeg"/><Default Extension="png" ContentType="image/png"/><Default Extension="xlsx" ContentType="application/vnd.openxmlformats-officedocument.spreadsheetml.sheet"/>"#);
    let mut khai = |duong: String, l: &str| {
        let _ = write!(loai, r#"<Override PartName="/{duong}" ContentType="application/vnd.openxmlformats-{l}+xml"/>"#);
    };
    khai("ppt/presentation.xml".into(), "officedocument.presentationml.presentation.main");
    khai("ppt/slideMasters/slideMaster1.xml".into(), "officedocument.presentationml.slideMaster");
    khai("ppt/theme/theme1.xml".into(), "officedocument.theme");
    khai("docProps/core.xml".into(), "package.core-properties");
    khai("docProps/app.xml".into(), "officedocument.extended-properties");
    (1..=n).for_each(|i| khai(format!("ppt/slideLayouts/slideLayout{i}.xml"), "officedocument.presentationml.slideLayout"));
    (1..=so).for_each(|i| khai(format!("ppt/slides/slide{i}.xml"), "officedocument.presentationml.slide"));
    (1..=so_bd).for_each(|i| khai(format!("ppt/charts/chart{i}.xml"), "officedocument.drawingml.chart"));
    if co_ghi_chu {
        khai("ppt/notesMasters/notesMaster1.xml".into(), "officedocument.presentationml.notesMaster");
        khai("ppt/theme/theme2.xml".into(), "officedocument.theme");
        trang.iter().enumerate().filter(|(_, t)| !t.ghi_chu.is_empty()).for_each(|(i, _)| khai(format!("ppt/notesSlides/notesSlide{}.xml", i + 1), "officedocument.presentationml.notesSlide"));
    }
    let loai = format!(r#"{DAU}<Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types">{loai}</Types>"#);

    for (i, b) in bang_do.iter().enumerate() {
        let i = i + 1;
        them(format!("ppt/charts/chart{i}.xml"), bieu_do::xml(b));
        them(format!("ppt/charts/_rels/chart{i}.xml.rels"), rels(&[("rId1".into(), "package", format!("../embeddings/Microsoft_Excel_Sheet{i}.xlsx"))]));
    }
    for (i, b) in bang_do.iter().enumerate() {
        tep.push((format!("ppt/embeddings/Microsoft_Excel_Sheet{}.xlsx", i + 1), bieu_do::so_tinh(b).map_err(|e| loi(&e))?));
    }

    for (i, id) in da_anh.iter().enumerate() {
        let (nd, duoi) = &anh[*id];
        tep.push((format!("ppt/media/image{}.{duoi}", i + 1), nd.clone()));
    }

    // Chỉ ghi file, không ghi mục thư mục: PowerPoint báo file hỏng nếu có
    let mut z = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
    let kieu = zip::write::SimpleFileOptions::default();
    for (ten, nd) in std::iter::once(("[Content_Types].xml".to_string(), loai.into_bytes())).chain(tep) {
        z.start_file(ten, kieu).map_err(|e| loi(&e))?;
        z.write_all(&nd).map_err(|e| loi(&e))?;
    }
    Ok(z.finish().map_err(|e| loi(&e))?.into_inner())
}

#[cfg(test)]
mod tests;

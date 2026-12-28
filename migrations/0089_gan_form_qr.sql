-- Form tự tạo đã lưu nhưng chưa được gắn vào mẫu lần nào: quét mã không thấy form (L068). Gắn vào mẫu, thêm một bản lịch sử.
-- Không ghi `dang_nhap`: người có tài khoản mở được, người ngoài thì không, tới khi Sửa mẫu chọn. Form đã từng gắn rồi bỏ thì để yên.
WITH thieu AS (
    SELECT f.mau_id, jsonb_agg(jsonb_build_object('id', f.id::text, 'ten', f.ten, 'dang_nhap', NULL) ORDER BY f.luc, f.id) AS them
    FROM qr_form f
    JOIN qr_mau m ON m.id = f.mau_id AND NOT m.da_xoa
    WHERE NOT f.da_xoa
      AND NOT coalesce(m.cau_hinh->'form_tt', '[]') @> jsonb_build_array(jsonb_build_object('id', f.id::text))
      AND NOT EXISTS (SELECT 1 FROM qr_ban b WHERE b.mau_id = f.mau_id AND coalesce(b.cau_hinh->'form_tt', '[]') @> jsonb_build_array(jsonb_build_object('id', f.id::text)))
    GROUP BY f.mau_id
), sua AS (
    UPDATE qr_mau m SET ban = m.ban + 1, cau_hinh = jsonb_set(m.cau_hinh, '{form_tt}', coalesce(m.cau_hinh->'form_tt', '[]') || t.them)
    FROM thieu t WHERE m.id = t.mau_id
    RETURNING m.id, m.ban, m.ten, m.cau_hinh, m.nguoi
)
INSERT INTO qr_ban (mau_id, ban, ten, cau_hinh, viec, nguoi) SELECT id, ban, ten, cau_hinh, 'sua', nguoi FROM sua;

INSERT INTO bong_bong_tin (ung_dung, noi_dung)
SELECT v.a, v.b FROM (VALUES
    ('tool', 'Mới: Tạo form QR xong là quét thấy ngay, không phải lưu lại mẫu. Nút Quét mã QR ở đầu trang mở camera, quét tem là vào form.')
) AS v (a, b) WHERE NOT EXISTS (SELECT 1 FROM bong_bong_tin t WHERE t.ung_dung = v.a AND t.noi_dung = v.b);

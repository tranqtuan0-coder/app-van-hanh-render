-- Ảnh phiếu sửa chữa nằm trong ô của Google Sheet (người dùng yêu cầu 28/12/2026). Mặc định tắt. Chỉ THÊM cột.
ALTER TABLE facility_repair_settings
    ADD COLUMN anh_trong_o BOOLEAN     NOT NULL DEFAULT false,
    -- Admin bấm "Đưa ảnh vào ô ngay"
    ADD COLUMN anh_ngay    BOOLEAN     NOT NULL DEFAULT false,
    ADD COLUMN anh_luc     TIMESTAMPTZ,
    ADD COLUMN anh_ok      BOOLEAN,
    ADD COLUMN anh_tin     TEXT;

INSERT INTO bong_bong_tin (ung_dung, noi_dung) VALUES
    ('suachua', 'Mới: ảnh của phiếu có thể nằm ngay trong ô của Google Sheet, thay cho link. Admin bật ở Cài đặt dữ liệu › Sửa chữa.');

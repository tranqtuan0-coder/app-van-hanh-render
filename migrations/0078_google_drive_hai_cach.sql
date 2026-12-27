-- Hai cách gửi file lên Google Drive chạy song song, admin gốc chọn (người dùng chốt 27/12/2026). Chỉ THÊM.
-- CHUNG = mọi file gửi bằng tài khoản Google của admin gốc (google_drive_app.nguoi_id); RIENG = tài khoản Google của người gửi.
ALTER TABLE google_drive_app ADD COLUMN cach TEXT NOT NULL DEFAULT 'CHUNG' CHECK (cach IN ('CHUNG', 'RIENG'));

-- Người được chọn khác cách chung; không có dòng = theo cách chung.
CREATE TABLE google_drive_cach (
    user_id UUID PRIMARY KEY REFERENCES users (id) ON DELETE CASCADE,
    cach    TEXT NOT NULL CHECK (cach IN ('CHUNG', 'RIENG'))
);

INSERT INTO bong_bong_tin (ung_dung, noi_dung) VALUES
    ('hoso', 'Thay đổi: file gửi lên Google Drive giờ dùng tài khoản chung của app. Bạn chỉ phải kết nối Google khi admin chọn cho bạn dùng tài khoản riêng.'),
    ('suachua', 'Thay đổi: ảnh gửi lên Google Drive giờ dùng tài khoản chung của app. Bạn chỉ phải kết nối Google khi admin chọn cho bạn dùng tài khoản riêng.');

-- Mỗi người kết nối Google Drive của mình; ảnh, hồ sơ người đó gửi tính vào dung lượng Google của người đó
-- (người dùng chốt 27/12/2026: "tính vào tài khoản người gửi"). Chỉ THÊM.
-- Mã kết nối (OAuth client) do admin gốc dán một lần. client_secret và refresh_token là bí mật: không trả ra trình duyệt, không ghi log.
CREATE TABLE google_drive_app (
    mot           BOOLEAN PRIMARY KEY DEFAULT true CHECK (mot),
    client_id     TEXT        NOT NULL,
    client_secret TEXT        NOT NULL,
    nguoi_id      UUID        REFERENCES users (id) ON DELETE SET NULL,
    luc           TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE TABLE google_drive_nguoi (
    user_id       UUID PRIMARY KEY REFERENCES users (id) ON DELETE CASCADE,
    email         TEXT        NOT NULL,
    refresh_token TEXT        NOT NULL,
    -- Google không nhận nữa (đã thu quyền, hết hạn): câu báo, người đó phải kết nối lại
    loi           TEXT        NOT NULL DEFAULT '',
    luc           TIMESTAMPTZ NOT NULL DEFAULT now()
);

INSERT INTO bong_bong_tin (ung_dung, noi_dung) VALUES
    ('hoso', 'Mới: file bạn lưu lên Google Drive tính vào tài khoản Google của bạn. Kết nối một lần ở Cài đặt › Tài khoản của tôi.'),
    ('suachua', 'Mới: ảnh bạn gửi lên Google Drive tính vào tài khoản Google của bạn. Kết nối một lần ở Cài đặt › Tài khoản của tôi.');

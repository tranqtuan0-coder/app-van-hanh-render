-- Tool hỗ trợ › Chèn ảnh vào ô (người dùng chốt 25/12/2026). Chỉ THÊM bảng mới.

-- File đang mở của từng người: file nhận ảnh, hoặc file Excel để lấy ảnh. Dữ liệu tạm, quá một ngày thì xóa.
CREATE TABLE chen_anh_tep (
    id       UUID        PRIMARY KEY DEFAULT gen_random_uuid(),
    nguoi_id UUID        NOT NULL REFERENCES users (id) ON DELETE CASCADE,
    ten      TEXT        NOT NULL,
    nd       BYTEA       NOT NULL,
    drive_id TEXT,
    -- Dấu của file trên Drive lúc đọc: khác đi thì file đã bị sửa
    dau      TEXT        NOT NULL DEFAULT '',
    luc      TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE INDEX chen_anh_tep_nguoi_idx ON chen_anh_tep (nguoi_id);

-- Ảnh đã nén, chờ ghi vào file
CREATE TABLE chen_anh_anh (
    id       UUID        PRIMARY KEY DEFAULT gen_random_uuid(),
    nguoi_id UUID        NOT NULL REFERENCES users (id) ON DELETE CASCADE,
    nd       BYTEA       NOT NULL,
    luc      TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE INDEX chen_anh_anh_nguoi_idx ON chen_anh_anh (nguoi_id);

-- Mỗi lần chèn. `goc`, `moi` (file trước, sau khi chèn) chỉ giữ 30 ngày.
CREATE TABLE chen_anh_lan (
    id        UUID        PRIMARY KEY DEFAULT gen_random_uuid(),
    nguoi_id  UUID        REFERENCES users (id) ON DELETE SET NULL,
    nguoi     TEXT        NOT NULL,
    luc       TIMESTAMPTZ NOT NULL DEFAULT now(),
    ten       TEXT        NOT NULL,
    trang     TEXT        NOT NULL,
    so_anh    INTEGER     NOT NULL,
    drive_id  TEXT,
    goc       BYTEA,
    moi       BYTEA,
    dau_moi   TEXT        NOT NULL DEFAULT '',
    -- false: đã gửi file lên Google mà chưa biết kết quả
    xong      BOOLEAN     NOT NULL DEFAULT false,
    tra_lai   TIMESTAMPTZ,
    nguoi_tra TEXT        NOT NULL DEFAULT ''
);
CREATE INDEX chen_anh_lan_luc_idx ON chen_anh_lan (luc DESC);

INSERT INTO bong_bong_tin (ung_dung, noi_dung) VALUES
    ('tool', 'Mới: Chèn ảnh vào ô. Đưa nhiều ảnh vào cột ảnh của file Excel trên Google Drive hoặc trong máy, ghép theo ID, tên, thời gian chụp.');

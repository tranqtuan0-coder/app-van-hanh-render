-- Tạo mã QR code: form tự tạo, dữ liệu gửi từ form (đợt 1: lưu trong app). Chỉ THÊM bảng mới.

CREATE TABLE qr_form (
    id       UUID        PRIMARY KEY DEFAULT gen_random_uuid(),
    mau_id   UUID        NOT NULL REFERENCES qr_mau (id) ON DELETE CASCADE,
    ten      TEXT        NOT NULL,
    cau_hinh JSONB       NOT NULL,
    ban      INTEGER     NOT NULL DEFAULT 1,
    da_xoa   BOOLEAN     NOT NULL DEFAULT false,
    -- Người lưu lần cuối: khi có người quét, app đọc nguồn theo quyền của người này
    nguoi_id UUID        REFERENCES users (id) ON DELETE SET NULL,
    nguoi    TEXT        NOT NULL,
    luc      TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE UNIQUE INDEX qr_form_ten_idx ON qr_form (mau_id, lower(ten)) WHERE NOT da_xoa;

-- Mỗi lần lưu, khôi phục, xóa là một bản
CREATE TABLE qr_form_ban (
    form_id  UUID        NOT NULL REFERENCES qr_form (id) ON DELETE CASCADE,
    ban      INTEGER     NOT NULL,
    mau_id   UUID        NOT NULL REFERENCES qr_mau (id) ON DELETE CASCADE,
    ten      TEXT        NOT NULL,
    cau_hinh JSONB       NOT NULL,
    viec     TEXT        NOT NULL CHECK (viec IN ('tao', 'sao', 'sua', 'khoi_phuc', 'xoa')),
    tu_ban   TEXT        NOT NULL DEFAULT '',
    nguoi    TEXT        NOT NULL,
    luc      TIMESTAMPTZ NOT NULL DEFAULT now(),
    PRIMARY KEY (form_id, ban)
);
CREATE INDEX qr_form_ban_luc_idx ON qr_form_ban (luc DESC);

-- Mỗi lần gửi form là một dòng. `gia_tri`: mã ô -> chữ đã nhập (ô ảnh: số ảnh)
CREATE TABLE qr_form_gui (
    id       UUID        PRIMARY KEY,
    form_id  UUID        NOT NULL REFERENCES qr_form (id) ON DELETE CASCADE,
    ban      INTEGER     NOT NULL,
    ma       TEXT        NOT NULL,
    ten      TEXT        NOT NULL,
    gia_tri  JSONB       NOT NULL,
    nguoi_id UUID        REFERENCES users (id) ON DELETE SET NULL,
    nguoi    TEXT        NOT NULL,
    luc      TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE INDEX qr_form_gui_idx ON qr_form_gui (form_id, luc DESC);

CREATE TABLE qr_form_anh (
    id      UUID        PRIMARY KEY DEFAULT gen_random_uuid(),
    gui_id  UUID        NOT NULL REFERENCES qr_form_gui (id) ON DELETE CASCADE,
    o       TEXT        NOT NULL,
    stt     INTEGER     NOT NULL,
    du_lieu BYTEA       NOT NULL,
    luc     TIMESTAMPTZ NOT NULL DEFAULT now(),
    UNIQUE (gui_id, o, stt)
);

INSERT INTO bong_bong_tin (ung_dung, noi_dung) VALUES
    ('tool', 'Mới: Tạo mã QR code có form tự tạo. Quét mã, điền form trên điện thoại, xem và xuất dữ liệu đã gửi trong Tool hỗ trợ.');

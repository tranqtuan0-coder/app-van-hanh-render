-- Bot Zalo tự báo khi app có thay đổi (người dùng 31/12/2026: "app có thay đổi mới đều có thể báo được, nhưng phải do người dùng chọn nội dung"). Chỉ THÊM.
CREATE TABLE zalo_tu_bao (
    id       UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    ten      TEXT        NOT NULL,
    -- Mã nội dung: 'beo' hoặc mã bảng trong `server/zalo/bang.rs`
    noi_dung TEXT[]      NOT NULL,
    -- Báo khi có dòng mới, dòng sửa, dòng xóa
    moi      BOOLEAN     NOT NULL DEFAULT true,
    sua      BOOLEAN     NOT NULL DEFAULT true,
    xoa      BOOLEAN     NOT NULL DEFAULT false,
    bat      BOOLEAN     NOT NULL DEFAULT false,
    -- Nhóm không có tài khoản: số liệu gửi vào nhóm theo quyền của admin gốc lưu sau cùng
    nguoi_dat UUID       REFERENCES users (id) ON DELETE SET NULL,
    gui_luc  TIMESTAMPTZ,
    ket_qua  TEXT        NOT NULL DEFAULT '',
    tao_luc  TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE TABLE zalo_tu_bao_nguoi (
    tu_bao  UUID NOT NULL REFERENCES zalo_tu_bao (id) ON DELETE CASCADE,
    zalo_id TEXT NOT NULL REFERENCES zalo_nguoi (zalo_id) ON DELETE CASCADE,
    PRIMARY KEY (tu_bao, zalo_id)
);
CREATE INDEX zalo_tu_bao_nguoi_zalo ON zalo_tu_bao_nguoi (zalo_id);

CREATE TABLE zalo_tu_bao_nhom (
    tu_bao UUID NOT NULL REFERENCES zalo_tu_bao (id) ON DELETE CASCADE,
    chat   TEXT NOT NULL REFERENCES zalo_nhom (chat) ON DELETE CASCADE,
    PRIMARY KEY (tu_bao, chat)
);
CREATE INDEX zalo_tu_bao_nhom_chat ON zalo_tu_bao_nhom (chat);

-- Bảng ở lần đọc trước, để biết lần này có gì khác. Chỉ có dòng của nội dung đang bật.
CREATE TABLE zalo_tu_bao_moc (
    ma   TEXT PRIMARY KEY,
    bang JSONB       NOT NULL,
    luc  TIMESTAMPTZ NOT NULL DEFAULT clock_timestamp()
);

INSERT INTO bong_bong_tin (ung_dung, noi_dung) VALUES
    ('maintenance', 'Mới: bot Zalo tự báo khi app có thay đổi (phiếu mới, tiệc mới, BEO cập nhật…). Admin chọn nội dung và người nhận ở Cài đặt › Cài đặt dữ liệu › Kết nối, mục G, phần Tự báo khi có thay đổi.');

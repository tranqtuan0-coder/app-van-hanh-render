-- File Excel, CSV vừa chọn để lấy dữ liệu: giữ tạm nội dung từng tab để tick nhiều tab, nhiều file rồi đưa vào một lần.
-- Chỉ THÊM bảng mới. Tự xóa sau 6 giờ (xem src/server/nhieu_bang.rs).
CREATE TABLE bang_tam (
    id       UUID        PRIMARY KEY DEFAULT gen_random_uuid(),
    nguoi_id UUID        NOT NULL REFERENCES users (id) ON DELETE CASCADE,
    ten      TEXT        NOT NULL,
    luc      TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE INDEX bang_tam_nguoi_idx ON bang_tam (nguoi_id, luc);

CREATE TABLE bang_tam_tab (
    tep_id UUID  NOT NULL REFERENCES bang_tam (id) ON DELETE CASCADE,
    stt    INT   NOT NULL,
    ten    TEXT  NOT NULL,
    luoi   JSONB NOT NULL,
    PRIMARY KEY (tep_id, stt)
);

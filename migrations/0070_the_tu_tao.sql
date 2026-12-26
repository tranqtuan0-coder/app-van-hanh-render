-- Thẻ tự tạo (Cài đặt dữ liệu › Thêm thẻ). Chỉ THÊM bảng mới.
-- Xóa thẻ, dòng, ảnh, file là xóa thật (người dùng chốt 25/12/2026); dòng và file đi theo thẻ.
CREATE TABLE the_tu_tao (
    -- Khóa thẻ trong app = 'tt' || so; số không dùng lại nên dữ liệu, quyền của thẻ cũ không lẫn sang thẻ mới
    so         INT         GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    cau_hinh   JSONB       NOT NULL,
    nguoi_id   UUID        REFERENCES users (id) ON DELETE SET NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    -- Tăng mỗi lần sửa: hai Admin cùng sửa thì người lưu sau được báo, không ghi đè
    ban        INT         NOT NULL DEFAULT 1,
    -- Lần gần nhất đọc hoặc ghi Google Sheet của thẻ, và câu báo khi lỗi
    sheet_luc  TIMESTAMPTZ,
    -- Lần thử gần nhất, kể cả lần lỗi
    sheet_thu  TIMESTAMPTZ,
    -- Dòng cuối của Sheet trước lần gửi chưa rõ kết quả: lần sau tìm từ đây xem đã ghi chưa. NULL = không có lần nào dở dang
    sheet_tu   INT,
    sheet_loi  TEXT        NOT NULL DEFAULT ''
);

CREATE TABLE the_tu_tao_dong (
    id         BIGINT      GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    the_so     INT         NOT NULL REFERENCES the_tu_tao (so) ON DELETE CASCADE,
    -- Mã ô → chữ (dạng chuẩn, xem src/the_tu_tao/mod.rs)
    du_lieu    JSONB       NOT NULL,
    -- Ngày của dòng để lọc theo tháng: ô Ngày đầu tiên, không có thì ngày nhập
    ngay       DATE        NOT NULL,
    nguoi_id   UUID        REFERENCES users (id) ON DELETE SET NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    ban        INT         NOT NULL DEFAULT 1,
    -- Lúc đã ghi dòng này lên Google Sheet (thẻ chọn "Lưu trong app + ghi ra Google Sheet"); NULL = chưa ghi
    len_sheet  TIMESTAMPTZ
);
CREATE INDEX the_tu_tao_dong_ngay_idx ON the_tu_tao_dong (the_so, ngay DESC, id DESC);

CREATE TABLE the_tu_tao_tep (
    id         UUID        PRIMARY KEY DEFAULT gen_random_uuid(),
    dong_id    BIGINT      NOT NULL REFERENCES the_tu_tao_dong (id) ON DELETE CASCADE,
    -- Mã ô ảnh, file
    o          TEXT        NOT NULL,
    ten        TEXT        NOT NULL,
    kieu       TEXT        NOT NULL,
    du_lieu    BYTEA       NOT NULL CHECK (octet_length(du_lieu) BETWEEN 1 AND 10485760),
    nguoi_id   UUID        REFERENCES users (id) ON DELETE SET NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE INDEX the_tu_tao_tep_dong_idx ON the_tu_tao_tep (dong_id);

-- Thẻ Báo cáo (PowerPoint), người dùng chốt 27/12/2026. Chỉ THÊM.
-- noi_dung = cách dựng (nguồn, slide, kiểu, màu; đổi kỳ là tính lại); du_lieu = số đã tính của từng slide, đứng yên tới khi cập nhật.
CREATE TABLE bao_cao (
    id        UUID        PRIMARY KEY DEFAULT gen_random_uuid(),
    noi_dung  JSONB       NOT NULL,
    du_lieu   JSONB       NOT NULL,
    ban       INT         NOT NULL DEFAULT 1,
    tao_boi   UUID        REFERENCES users (id) ON DELETE SET NULL,
    tao_luc   TIMESTAMPTZ NOT NULL DEFAULT now(),
    sua_luc   TIMESTAMPTZ NOT NULL DEFAULT now(),
    so_luc    TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE INDEX bao_cao_sua_luc_idx ON bao_cao (sua_luc DESC);

-- Mẫu đã lưu: chỉ cách dựng, dùng cho kỳ bất kỳ.
CREATE TABLE bao_cao_mau (
    id       UUID        PRIMARY KEY DEFAULT gen_random_uuid(),
    ten      TEXT        NOT NULL CHECK (char_length(ten) BETWEEN 1 AND 80),
    noi_dung JSONB       NOT NULL,
    tao_boi  UUID        REFERENCES users (id) ON DELETE SET NULL,
    luc      TIMESTAMPTZ NOT NULL DEFAULT now()
);

-- Bảng màu tự tạo, dùng chung.
CREATE TABLE bao_cao_bang_mau (
    id      UUID        PRIMARY KEY DEFAULT gen_random_uuid(),
    ten     TEXT        NOT NULL CHECK (char_length(ten) BETWEEN 1 AND 40),
    mau     JSONB       NOT NULL,
    tao_boi UUID        REFERENCES users (id) ON DELETE SET NULL,
    luc     TIMESTAMPTZ NOT NULL DEFAULT now()
);

-- Nhật ký tải file có thêm định dạng PowerPoint
ALTER TABLE export_logs DROP CONSTRAINT export_logs_format_check;
ALTER TABLE export_logs ADD CONSTRAINT export_logs_format_check CHECK (format IN ('csv', 'xlsx', 'pdf', 'pptx'));

INSERT INTO bong_bong_tin (ung_dung, noi_dung) VALUES
    ('baocao', 'Mới: thẻ Báo cáo. Chọn kỳ và nguồn, app gợi ý slide, đổi kiểu, đổi màu rồi tải về PowerPoint.');

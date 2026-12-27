-- Thẻ Báo cáo phần 2: nguồn bên ngoài, ghép nguồn, so sánh chéo (người dùng chốt 27/12/2026). Chỉ THÊM.
-- Tab của file Excel, CSV dùng trong báo cáo: giữ cùng báo cáo để cập nhật số liệu, đổi kỳ. Google Sheet không giữ, đọc lại từ link.
CREATE TABLE bao_cao_tep (
    id      UUID        PRIMARY KEY DEFAULT gen_random_uuid(),
    ten     TEXT        NOT NULL,
    tab     TEXT        NOT NULL,
    luoi    JSONB       NOT NULL,
    tao_boi UUID        REFERENCES users (id) ON DELETE SET NULL,
    luc     TIMESTAMPTZ NOT NULL DEFAULT now()
);

INSERT INTO bong_bong_tin (ung_dung, noi_dung) VALUES
    ('baocao', 'Mới: báo cáo lấy được số từ Google Sheet, Excel, CSV; ghép nhiều nguồn; so sánh chéo hai nguồn.');

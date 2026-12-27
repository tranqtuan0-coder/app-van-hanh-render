-- Thẻ Báo cáo phần 2b: ảnh bìa tự chọn, ảnh trước / sau (người dùng chốt 27/12/2026). Chỉ THÊM.
-- Ảnh giữ cùng báo cáo để file tải về luôn đủ ảnh. quyen = bộ số phải có quyền xem mới thấy ảnh (ảnh lấy từ phiếu sửa chữa); rỗng = ai xem báo cáo cũng thấy.
CREATE TABLE bao_cao_anh (
    id      UUID        PRIMARY KEY DEFAULT gen_random_uuid(),
    du_lieu BYTEA       NOT NULL,
    mime    TEXT        NOT NULL CHECK (mime IN ('image/jpeg', 'image/png')),
    rong    INT         NOT NULL,
    cao     INT         NOT NULL,
    quyen   TEXT        NOT NULL DEFAULT '',
    nguon   TEXT        NOT NULL DEFAULT '',
    tao_boi UUID        REFERENCES users (id) ON DELETE SET NULL,
    luc     TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE INDEX bao_cao_anh_nguon_idx ON bao_cao_anh (nguon) WHERE nguon <> '';

INSERT INTO bong_bong_tin (ung_dung, noi_dung) VALUES
    ('baocao', 'Mới: đổi ảnh và mẫu bìa, chèn ảnh vào slide, thêm slide mẫu, kế hoạch kỳ tiếp chọn việc từ các thẻ.');

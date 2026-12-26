-- Nhật ký tải file: thêm dạng PDF (CHECKS-CC-DC in ra PDF).
ALTER TABLE export_logs DROP CONSTRAINT export_logs_format_check;
ALTER TABLE export_logs ADD CONSTRAINT export_logs_format_check CHECK (format IN ('csv', 'xlsx', 'pdf'));

INSERT INTO bong_bong_tin (ung_dung, noi_dung) VALUES
    ('tool', 'Chèn ảnh vào ô: mở nhiều file, chọn nhiều sheet, chèn một lượt.');

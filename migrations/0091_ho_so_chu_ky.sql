-- Hồ sơ: chu kỳ tự đồng bộ Google Sheet vào database (phút). NULL = chỉ khi bấm Đồng bộ app. Chỉ THÊM.
ALTER TABLE ho_so_settings ADD COLUMN IF NOT EXISTS chu_ky INT DEFAULT 15 CHECK (chu_ky IS NULL OR chu_ky BETWEEN 5 AND 10080);

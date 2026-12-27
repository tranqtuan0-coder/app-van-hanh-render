-- Bản cập nhật số 2 của nhóm "Vật tư": lượt lấy từ một nguồn Google Sheet đồng bộ theo lịch (Cài đặt dữ liệu › Vật tư).
-- NULL = nhập trong app, hoặc đưa vào một lần. Không khóa ngoại vì bảng nguồn ở database chính.
ALTER TABLE vat_tu_phieu ADD COLUMN IF NOT EXISTS nguon UUID;
CREATE INDEX IF NOT EXISTS vat_tu_phieu_nguon_idx ON vat_tu_phieu (nguon) WHERE nguon IS NOT NULL;

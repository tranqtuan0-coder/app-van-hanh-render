-- Lịch sử sửa chữa: đổi ID, tên thiết bị trong app thì Sheet cũng đổi theo, qua Chờ duyệt ghi Sheet (người dùng, 25/12/2026:
-- "Nếu đã duyệt trên app thì sheet phải được đổi theo app"). Chỉ THÊM loại nguồn và một bảng mới.
ALTER TABLE sheet_cho_ghi DROP CONSTRAINT sheet_cho_ghi_kind_check;
ALTER TABLE sheet_cho_ghi ADD CONSTRAINT sheet_cho_ghi_kind_check
    CHECK (kind IN ('equipment', 'maintenance_log', 'repair_log', 'common_data', 'energy_dien', 'energy_nuoc_cap', 'energy_w_cafe', 'energy_nuoc_thai'));

-- Dấu nhận dạng dòng sửa chữa tính theo tên, ID nên ghi lên Sheet xong thì dấu đổi. Dự định ghi trước khi gửi lệnh:
-- máy chủ dừng hay mất mạng giữa chừng thì lượt sau vẫn đổi dấu đúng, không lặp dòng.
CREATE TABLE sheet_doi_dau (
    source_id UUID NOT NULL REFERENCES sheet_sources (id) ON DELETE CASCADE,
    cu        TEXT NOT NULL,
    moi       TEXT NOT NULL,
    PRIMARY KEY (source_id, cu)
);

-- Mỗi nguồn nhớ cột nào trong file là nội dung nào của app (người dùng 28/12/2026: "không ép cứng bất kỳ 1 file nội dung nào ở trong code"). Chỉ THÊM.
ALTER TABLE sheet_sources ADD COLUMN ghep_cot JSONB NOT NULL DEFAULT '{}'::jsonb;

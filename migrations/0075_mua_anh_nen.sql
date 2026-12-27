-- Giao diện theo mùa: ảnh nền Admin chọn cho từng ngày lễ. Rỗng = theo danh mục trong code (src/api/mua_canh.rs).
ALTER TABLE mua_trang_tri ADD COLUMN canh TEXT NOT NULL DEFAULT '';

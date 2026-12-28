-- Ảnh đã nằm trong ô của Google Sheet chưa. Trống: chưa đặt. XONG: app đã đặt. CO_ANH: ô có ảnh người khác đặt, app để nguyên.
-- CO_CHU: ô có chữ, công thức riêng hoặc đang ẩn, app ghi link như cũ.
ALTER TABLE facility_repair_photos ADD COLUMN trong_o TEXT CHECK (trong_o IN ('XONG', 'CO_ANH', 'CO_CHU'));
-- Lần chèn (bảng chen_anh_lan ở database chính) đã đặt ảnh này: Admin trả lại lần đó thì app biết ô không còn ảnh.
ALTER TABLE facility_repair_photos ADD COLUMN trong_o_lan UUID;

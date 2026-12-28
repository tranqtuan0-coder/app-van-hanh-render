-- Sheet yêu cầu sửa chữa: Admin chọn hàng tiêu đề (cột header_row có sẵn) và cột nào là nội dung nào; rỗng = nhận theo tên cột quen như trước.
ALTER TABLE facility_repair_settings ADD COLUMN ghep_cot JSONB NOT NULL DEFAULT '{}';

INSERT INTO bong_bong_tin (ung_dung, noi_dung) VALUES
    ('suachua', 'Mới: Sheet yêu cầu sửa chữa chọn được tab, hàng tiêu đề và cột ở Cài đặt dữ liệu, không cần đặt đúng tên cột.'),
    ('tool', 'Mới: Chuyển đổi dữ liệu so được bảng tổng số lượng với bảng chi tiết từng món, báo đủ, thiếu, dư. Bấm Cùng món, Khác món không tải lại trang.');

-- Người theo dõi được thêm và sửa dòng của mình (người dùng yêu cầu 26/12/2026: quyền thêm, sửa mặc định mở, có ô tích để khóa).
-- Chỉ THÊM vai trò; công tắc, bộ phận và ngoại lệ từng người đã đặt giữ nguyên. Dòng quyền mới tự tạo khi app khởi động.
UPDATE feature_settings
SET allowed_roles = array_append(allowed_roles, 'VIEWER'), updated_at = now()
WHERE feature_key IN ('maintenance.equipment_add', 'maintenance.equipment_update', 'maintenance.repair_add', 'nangluong.nhap',
                      'hoso.add_new', 'hoso.guide_add', 'vattu.phieu_ghi', 'vattu.kiem_ghi')
  AND NOT 'VIEWER' = ANY (allowed_roles);

INSERT INTO bong_bong_tin (ung_dung, noi_dung) VALUES
    ('maintenance', 'Sửa được lần bảo trì, lần sửa chữa đã nhập. Người theo dõi sửa dòng của mình tới 24h ngày hôm sau.'),
    ('vattu', 'Sửa được lần nhập, xuất, chuyển kho, kiểm kê đã ghi. Người theo dõi sửa lần của mình tới 24h ngày hôm sau.'),
    ('nangluong', 'Người theo dõi nhập được số liệu ngày mới, sửa ngày mình nhập tới 24h ngày hôm sau.');

-- Nhật ký hoạt động: gộp đăng nhập, đăng xuất, thao tác, tải file; xóa nhật ký cũ theo khoảng ngày.

-- Loại máy lúc đăng nhập ('máy tính', 'điện thoại'...); trống = không rõ hoặc lượt có trước bản này
ALTER TABLE login_attempts ADD COLUMN thiet_bi TEXT NOT NULL DEFAULT '';

-- Bảng riêng: `login_attempts` dùng để đếm số lần sai mật khẩu, không xen lượt đăng xuất vào
CREATE TABLE dang_xuat (
    id         BIGSERIAL   PRIMARY KEY,
    user_id    UUID        NOT NULL REFERENCES users (id) ON DELETE CASCADE,
    ip         TEXT        NOT NULL DEFAULT '',
    thiet_bi   TEXT        NOT NULL DEFAULT '',
    created_at TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE INDEX dang_xuat_created_idx ON dang_xuat (created_at DESC);

-- kind = 'nhat_ky': {"thang": N} = tự xóa nhật ký cũ hơn N tháng, 0 = không tự xóa
ALTER TABLE server_settings
    DROP CONSTRAINT server_settings_kind_check,
    ADD CONSTRAINT server_settings_kind_check CHECK (kind IN ('mail', 'main_database', 'nhat_ky'));

-- Nhật ký vẫn chỉ được thêm. Xóa chỉ chạy trong giao dịch của chức năng xóa nhật ký cũ (đặt `app.xoa_nhat_ky`),
-- và dòng ghi lại lần xóa (`entity_type = 'nhat_ky'`) thì không xóa được.
CREATE OR REPLACE FUNCTION forbid_history_changes()
RETURNS TRIGGER AS $$
BEGIN
    IF TG_OP = 'DELETE' AND current_setting('app.xoa_nhat_ky', true) = 'co' AND OLD.entity_type <> 'nhat_ky' THEN
        RETURN OLD;
    END IF;
    RAISE EXCEPTION 'maintenance_history chỉ được thêm mới, không được sửa hoặc xóa';
END;
$$ LANGUAGE plpgsql;

CREATE OR REPLACE FUNCTION forbid_log_changes()
RETURNS TRIGGER AS $$
BEGIN
    IF TG_OP = 'DELETE' AND current_setting('app.xoa_nhat_ky', true) = 'co' THEN
        RETURN OLD;
    END IF;
    RAISE EXCEPTION 'Nhật ký chỉ được thêm mới, không được sửa hoặc xóa';
END;
$$ LANGUAGE plpgsql;

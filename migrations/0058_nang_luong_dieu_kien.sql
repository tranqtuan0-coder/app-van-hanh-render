-- Năng Lượng: Điều kiện kiểm tra số liệu bất thường và ngày bắt đầu tự lấy Sự kiện, Số line sảnh từ Lịch tiệc
-- (người dùng chốt 1a, 24/12/2026). Chỉ THÊM. `nguong` = {"<loại nguồn>": {"bat": bool, "cao": %, "thap": %}}, thiếu thì theo mặc định.
CREATE TABLE IF NOT EXISTS nang_luong_dieu_kien (
    id         INT         PRIMARY KEY CHECK (id = 1),
    tu_ngay    DATE        NOT NULL,
    nguong     JSONB       NOT NULL DEFAULT '{}',
    doi_su_kien BOOLEAN    NOT NULL DEFAULT true,
    doi_line   BOOLEAN     NOT NULL DEFAULT true,
    lech_line  INT         NOT NULL DEFAULT 0,
    updated_by UUID,
    updated_at TIMESTAMPTZ NOT NULL DEFAULT now()
);
-- Ngày trước lần cập nhật này là dữ liệu cũ: giữ chữ người dùng gõ
INSERT INTO nang_luong_dieu_kien (id, tu_ngay) VALUES (1, (now() AT TIME ZONE 'Asia/Ho_Chi_Minh')::date) ON CONFLICT (id) DO NOTHING;

-- Đã lưu cài đặt ô "Cần xử lý hôm nay" từ trước thì thêm loại việc mới vào
UPDATE home_todo_settings SET kinds = array_append(kinds, 'nangluong.abnormal') WHERE NOT 'nangluong.abnormal' = ANY(kinds);

INSERT INTO bong_bong_tin (ung_dung, noi_dung) VALUES
    ('nangluong', 'Mới: báo số liệu bất thường ở Tổng quan. Sự kiện, Số line sảnh tự lấy từ Lịch tiệc, có ở cả 4 trang số liệu.');

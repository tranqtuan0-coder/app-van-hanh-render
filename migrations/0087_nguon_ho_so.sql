-- Hồ sơ: chọn được file, tab, hàng tiêu đề và cột cho Danh mục hồ sơ và Hướng dẫn vận hành (28/12/2026).
-- Giá trị mặc định giữ đúng cách đọc trước đây nên nơi đang dùng không phải làm lại gì.
ALTER TABLE ho_so_settings
    ADD COLUMN hang_tieu_de    INT   NOT NULL DEFAULT 0,
    ADD COLUMN ghep_cot        JSONB NOT NULL DEFAULT '{}',
    ADD COLUMN hd_sheet_id     TEXT  NOT NULL DEFAULT '',
    ADD COLUMN hd_tab          TEXT  NOT NULL DEFAULT 'HUONG DAN VAN HANH',
    ADD COLUMN hd_hang_tieu_de INT   NOT NULL DEFAULT 0,
    ADD COLUMN hd_ghep_cot     JSONB NOT NULL DEFAULT '{}',
    ADD COLUMN hd_folder_id    TEXT  NOT NULL DEFAULT '';

INSERT INTO bong_bong_tin (ung_dung, noi_dung) VALUES
    ('hoso', 'Mới: Hướng dẫn vận hành và Danh mục hồ sơ chọn được file Google Sheet, tab và cột ở Cài đặt dữ liệu, không cần đặt đúng tên tab, tên cột.'),
    ('nangluong', 'Mới: file thiếu cột tính toán (tiêu thụ, tổng, tiền) thì khi thêm nguồn chọn để app tự tính hoặc bỏ qua.'),
    ('maintenance', 'Mới: nhãn bộ lọc và đầu cột ghi theo tên cột trong file. File ghi "Bộ phận" thì bộ lọc cũng ghi "Bộ phận".'),
    ('hoso', 'Mới: nút lọc ở Hướng dẫn vận hành là đúng chữ ghi trong file.');

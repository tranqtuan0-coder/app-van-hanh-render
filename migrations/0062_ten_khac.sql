-- Tool hỗ trợ › Đổi ID thiết bị › Tên, ID khác nhau: cùng một thiết bị mà tên hoặc ID ở nơi khác không giống Danh sách thiết bị
-- (yêu cầu B1, B2 của "Phần 2 database"). Chỉ THÊM bảng mới. Không khóa ngoại tới danh sách thiết bị: có thể ở database khác.

-- Chỗ khác nhau Admin đã chấp nhận: không báo nữa. `ma_khac` rỗng = khác tên; có chữ = ID lạ trong lịch sử.
CREATE TABLE ten_khac_nhan (
    thiet_bi_id UUID        NOT NULL,
    ma_khac     TEXT        NOT NULL DEFAULT '',
    ten         TEXT        NOT NULL,
    nguoi       TEXT        NOT NULL,
    luc         TIMESTAMPTZ NOT NULL DEFAULT now(),
    PRIMARY KEY (thiet_bi_id, ma_khac, ten)
);

-- Mỗi lần đổi đồng loạt; `dong` giữ chữ cũ của từng chỗ để trả lại
CREATE TABLE ten_khac_lan (
    id         UUID        PRIMARY KEY DEFAULT gen_random_uuid(),
    nguoi      TEXT        NOT NULL,
    luc        TIMESTAMPTZ NOT NULL DEFAULT now(),
    dong       JSONB       NOT NULL,
    da_tra_lai BOOLEAN     NOT NULL DEFAULT false
);

INSERT INTO bong_bong_tin (ung_dung, noi_dung) VALUES
    ('maintenance', 'Mới: Tool hỗ trợ › Đổi ID thiết bị báo thiết bị có tên, ID ghi khác nhau và đổi đồng loạt.');

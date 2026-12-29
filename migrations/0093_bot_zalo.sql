-- Bot Zalo trả lời số liệu của app (người dùng chốt 29/12/2026: bot miễn phí; hỏi theo mẫu câu, không dùng AI; mỗi người chỉ thêm một lần,
-- admin gốc thêm ngay trong app). Chỉ THÊM.
-- token, bi_mat là bí mật: không trả ra trình duyệt, không ghi log.
CREATE TABLE zalo_bot (
    mot     BOOLEAN PRIMARY KEY DEFAULT true CHECK (mot),
    token   TEXT        NOT NULL,
    -- Zalo gửi kèm chuỗi này trong mỗi tin, để biết đúng là Zalo gọi
    bi_mat  TEXT        NOT NULL,
    ten     TEXT        NOT NULL DEFAULT '',
    -- Địa chỉ app đã báo cho Zalo; rỗng = chưa báo được
    dia_chi TEXT        NOT NULL DEFAULT '',
    loi     TEXT        NOT NULL DEFAULT '',
    luc     TIMESTAMPTZ NOT NULL DEFAULT now()
);

-- Người đã nhắn bot. user_id trống = chờ admin gốc thêm.
CREATE TABLE zalo_nguoi (
    zalo_id  TEXT PRIMARY KEY,
    ten      TEXT        NOT NULL DEFAULT '',
    -- Cuộc trò chuyện với bot, để nhắn khi được thêm
    chat     TEXT        NOT NULL,
    -- Mã ngắn bot báo cho người đó, để admin nhận đúng người (tên Zalo có thể trùng)
    ma       TEXT        NOT NULL,
    user_id  UUID        REFERENCES users (id) ON DELETE CASCADE,
    luc      TIMESTAMPTZ NOT NULL DEFAULT now(),
    -- Lần gần nhất bot trả lời khi chưa được thêm (không trả lời dồn dập cho người lạ)
    tra_luc  TIMESTAMPTZ
);

INSERT INTO bong_bong_tin (ung_dung, noi_dung) VALUES
    ('maintenance', 'Mới: hỏi số liệu qua bot Zalo. Admin gắn bot ở Cài đặt › Cài đặt dữ liệu › Kết nối, mục G.');

-- Bot Zalo trong nhóm (người dùng chốt 30/12/2026): báo cáo gửi được vào nhóm; trong nhóm chỉ người admin gốc chỉ định gọi được bot. Chỉ THÊM.
CREATE TABLE zalo_nhom (
    chat    TEXT PRIMARY KEY,
    -- Admin gốc đặt lúc thêm
    ten     TEXT        NOT NULL DEFAULT '',
    ma      TEXT        NOT NULL,
    duyet   BOOLEAN     NOT NULL DEFAULT false,
    luc     TIMESTAMPTZ NOT NULL DEFAULT now(),
    -- Lần gần nhất bot trả lời khi nhóm chưa được thêm
    tra_luc TIMESTAMPTZ
);

-- Ai đã gọi bot trong nhóm. user_id trống = chờ admin gốc cho phép, bot im; có = được gọi, trả lời theo quyền của tài khoản đó.
-- Không cần nhắn riêng cho bot trước, nên không nối với zalo_nguoi.
CREATE TABLE zalo_nhom_goi (
    chat    TEXT NOT NULL REFERENCES zalo_nhom (chat) ON DELETE CASCADE,
    zalo_id TEXT NOT NULL,
    ten     TEXT        NOT NULL DEFAULT '',
    user_id UUID        REFERENCES users (id) ON DELETE CASCADE,
    luc     TIMESTAMPTZ NOT NULL DEFAULT now(),
    PRIMARY KEY (chat, zalo_id)
);
CREATE INDEX zalo_nhom_goi_user ON zalo_nhom_goi (user_id);

CREATE TABLE zalo_bao_cao_nhom (
    bao_cao UUID NOT NULL REFERENCES zalo_bao_cao (id) ON DELETE CASCADE,
    chat    TEXT NOT NULL REFERENCES zalo_nhom (chat) ON DELETE CASCADE,
    PRIMARY KEY (bao_cao, chat)
);
CREATE INDEX zalo_bao_cao_nhom_chat ON zalo_bao_cao_nhom (chat);

-- Nhóm không có tài khoản: số liệu gửi vào nhóm lấy theo quyền của admin gốc lưu báo cáo sau cùng
ALTER TABLE zalo_bao_cao ADD COLUMN nguoi_dat UUID REFERENCES users (id) ON DELETE SET NULL;

INSERT INTO bong_bong_tin (ung_dung, noi_dung) VALUES
    ('maintenance', 'Mới: bot Zalo gửi báo cáo vào nhóm và trả lời trong nhóm khi người được chỉ định gọi. Admin thêm nhóm ở Cài đặt › Cài đặt dữ liệu › Kết nối, mục G.');

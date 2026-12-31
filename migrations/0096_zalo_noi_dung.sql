-- Chọn nội dung và từng chi tiết bot Zalo trả lời, gửi (người dùng 31/12/2026). Nội dung chưa có dòng = trả lời đủ mọi chi tiết. Chỉ THÊM.
CREATE TABLE zalo_noi_dung (
    -- Mã trong `api::zalo::BOT_CO`
    ma  TEXT PRIMARY KEY,
    -- false = bot không trả lời câu hỏi về nội dung này
    bat BOOLEAN NOT NULL DEFAULT true,
    -- Mã các chi tiết không gửi
    tat TEXT[]  NOT NULL DEFAULT '{}'
);

INSERT INTO bong_bong_tin (ung_dung, noi_dung) VALUES
    ('maintenance', 'Mới: bot Zalo gửi được chi tiết tiệc (phiếu BEO). Admin chọn từng chi tiết bot trả lời ở Cài đặt › Cài đặt dữ liệu › Kết nối, mục G.');

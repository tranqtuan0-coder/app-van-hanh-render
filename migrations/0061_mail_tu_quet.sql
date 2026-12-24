-- Tự quét mail phiếu BEO theo lịch và kết quả lần quét gần nhất (Cài đặt › Nguồn dữ liệu › Lịch tiệc). Bảng chỉ có một dòng.
CREATE TABLE mail_quet (
    mot      BOOLEAN     PRIMARY KEY DEFAULT TRUE CHECK (mot),
    -- Chu kỳ (phút); trống = chỉ khi bấm
    phut     INTEGER     CHECK (phut BETWEEN 5 AND 1440),
    luc      TIMESTAMPTZ,
    tu_dong  BOOLEAN     NOT NULL DEFAULT FALSE,
    nguoi    TEXT        NOT NULL DEFAULT '',
    ket_qua  JSONB,
    loi      TEXT        NOT NULL DEFAULT '',
    -- Hộp thư từ chối đăng nhập: ngừng tự quét tới khi cấu hình mail được sửa, để không bị khóa hộp thư
    sai_mk   BOOLEAN     NOT NULL DEFAULT FALSE,
    -- Một lượt tự quét đang chạy giữ tới lúc này, để hai máy chủ không quét chồng
    giu_toi  TIMESTAMPTZ
);
INSERT INTO mail_quet DEFAULT VALUES;

INSERT INTO bong_bong_tin (ung_dung, noi_dung) VALUES
    ('events', 'Mới: đặt được lịch tự quét mail phiếu BEO, ghép tay phiếu ngay trong Cài đặt › Nguồn dữ liệu › Lịch tiệc.');

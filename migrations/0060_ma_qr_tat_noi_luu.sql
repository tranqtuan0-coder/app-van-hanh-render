-- Tạo mã QR code: tắt / bật lại mã, form tự tạo ghi ra bảng tự tạo hoặc Google Sheet (người dùng 24/12/2026). Chỉ THÊM.

-- Tắt cả mẫu: mọi mã của mẫu quét không mở được, tới khi bật lại
ALTER TABLE qr_mau ADD COLUMN tat BOOLEAN NOT NULL DEFAULT false;

-- Mã đang tắt. Bảng riêng vì `qr_ma` viết lại mỗi lần đọc lại nguồn
CREATE TABLE qr_tat (
    mau_id UUID        NOT NULL REFERENCES qr_mau (id) ON DELETE CASCADE,
    ma     TEXT        NOT NULL,
    nguoi  TEXT        NOT NULL,
    luc    TIMESTAMPTZ NOT NULL DEFAULT now(),
    PRIMARY KEY (mau_id, ma)
);

-- Ai tắt, bật mã nào, lúc nào. `ma` trống = cả mẫu
CREATE TABLE qr_tat_ls (
    id     BIGINT      GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    mau_id UUID        NOT NULL REFERENCES qr_mau (id) ON DELETE CASCADE,
    ma     TEXT[]      NOT NULL DEFAULT '{}',
    tat    BOOLEAN     NOT NULL,
    nguoi  TEXT        NOT NULL,
    luc    TIMESTAMPTZ NOT NULL DEFAULT now()
);

-- Ghi ra nơi lưu ngoài: '' = chỉ lưu trong app, 'cho' = chờ ghi, 'thu' = đã gửi đi nhưng chưa biết kết quả, 'xong' = đã ghi
ALTER TABLE qr_form_gui ADD COLUMN ghi TEXT NOT NULL DEFAULT '' CHECK (ghi IN ('', 'cho', 'thu', 'xong'));
CREATE INDEX qr_form_gui_cho_idx ON qr_form_gui (form_id, luc) WHERE ghi IN ('cho', 'thu');

-- Lần ghi gần nhất của từng form
CREATE TABLE qr_form_ghi (
    form_id    UUID        PRIMARY KEY REFERENCES qr_form (id) ON DELETE CASCADE,
    xong_luc   TIMESTAMPTZ,
    loi        TEXT        NOT NULL DEFAULT '',
    -- Mã tra cứu, có trong nhật ký máy chủ
    ma_loi     TEXT        NOT NULL DEFAULT '',
    loi_luc    TIMESTAMPTZ,
    so_lan     INTEGER     NOT NULL DEFAULT 0,
    -- Số dòng của trang tính trước lần gửi gần nhất: dòng gửi dở chỉ tìm từ đây trở xuống
    dong_truoc INTEGER     NOT NULL DEFAULT 0,
    -- Một lượt ghi đang chạy giữ form tới lúc này, để hai lượt không ghi chồng
    giu_toi    TIMESTAMPTZ
);

INSERT INTO bong_bong_tin (ung_dung, noi_dung) VALUES
    ('tool', 'Mới: Tạo mã QR từ file Excel, CSV; tắt và bật lại từng mã; form tự tạo ghi được vào Google Sheet hoặc bảng có sẵn.');

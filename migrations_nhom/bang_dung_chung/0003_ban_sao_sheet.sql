-- Bản cập nhật số 3 của nhóm "Bảng dùng chung". Bảng này đi theo nhóm nên nằm đúng database mà Admin đặt cho nhóm.
-- Người dùng 29/12/2026: "Đã có database. Sao lại hỏi google sheet... Google sheet là chỉ mở khi đồng bộ thôi."
-- Bản trong database của từng tab Google Sheet mà form QR, báo cáo dùng. Chỉ THÊM.
CREATE TABLE IF NOT EXISTS ban_sao_sheet (
    sheet_id TEXT NOT NULL,
    -- Tab người dùng chọn; rỗng = file chỉ có một tab
    tab TEXT NOT NULL,
    ten_file TEXT NOT NULL DEFAULT '',
    ten_tab TEXT NOT NULL DEFAULT '',
    luoi JSONB NOT NULL DEFAULT '[]',
    -- Giá trị thật của ô số, ô ngày; chỉ báo cáo cần
    that JSONB,
    can_that BOOLEAN NOT NULL DEFAULT false,
    -- Lần đồng bộ được gần nhất; NULL = chưa được lần nào
    luc TIMESTAMPTZ,
    dau_luc TIMESTAMPTZ NOT NULL DEFAULT now(),
    thu_luc TIMESTAMPTZ NOT NULL DEFAULT now(),
    loi TEXT NOT NULL DEFAULT '',
    -- Phút; NULL = chỉ khi bấm
    chu_ky INT DEFAULT 15 CHECK (chu_ky IS NULL OR chu_ky BETWEEN 5 AND 10080),
    PRIMARY KEY (sheet_id, tab)
);

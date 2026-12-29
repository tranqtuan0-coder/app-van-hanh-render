-- Bản cập nhật số 2 của nhóm Hồ sơ. Bảng này đi theo nhóm nên nằm đúng database mà Admin đặt cho nhóm.
-- Người dùng 29/12/2026: "Google sheet là chỉ mở khi đồng bộ thôi."
-- Bản trong database của tab Danh mục hồ sơ và tab Hướng dẫn vận hành. Chỉ THÊM.
CREATE TABLE IF NOT EXISTS ho_so_ban_sao (
    sheet_id TEXT NOT NULL,
    tab TEXT NOT NULL,
    -- Các ô (chữ, số, link file) và danh sách chọn của cột; NULL = chưa đồng bộ được lần nào
    luoi JSONB,
    -- Lúc bắt đầu lần đọc được gần nhất
    luc TIMESTAMPTZ,
    thu_luc TIMESTAMPTZ NOT NULL DEFAULT now(),
    loi TEXT NOT NULL DEFAULT '',
    PRIMARY KEY (sheet_id, tab)
);

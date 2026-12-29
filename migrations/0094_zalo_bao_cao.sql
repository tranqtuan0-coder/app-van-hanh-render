-- Báo cáo tự gửi qua bot Zalo (người dùng chốt 29/12/2026: tin chữ; admin gốc chọn nội dung, lịch gửi, người nhận). Chỉ THÊM.
CREATE TABLE zalo_bao_cao (
    id       UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    ten      TEXT        NOT NULL,
    -- Mã phần nội dung, xem `api::zalo::NOI_DUNG`
    noi_dung TEXT[]      NOT NULL,
    kieu     TEXT        NOT NULL CHECK (kieu IN ('ngay', 'tuan', 'thang')),
    -- 0 = Thứ hai; chỉ dùng khi gửi hằng tuần
    thu      SMALLINT    NOT NULL DEFAULT 0 CHECK (thu BETWEEN 0 AND 6),
    -- Ngày trong tháng; tháng ngắn hơn thì gửi ngày cuối tháng
    ngay     SMALLINT    NOT NULL DEFAULT 1 CHECK (ngay BETWEEN 1 AND 31),
    -- Phút trong ngày, giờ Việt Nam
    phut     SMALLINT    NOT NULL CHECK (phut BETWEEN 0 AND 1439),
    bat      BOOLEAN     NOT NULL DEFAULT false,
    -- Lần gửi tới; trống = đang tắt
    ke_tiep  TIMESTAMPTZ,
    gui_luc  TIMESTAMPTZ,
    ket_qua  TEXT        NOT NULL DEFAULT '',
    tao_luc  TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE TABLE zalo_bao_cao_nguoi (
    bao_cao UUID NOT NULL REFERENCES zalo_bao_cao (id) ON DELETE CASCADE,
    zalo_id TEXT NOT NULL REFERENCES zalo_nguoi (zalo_id) ON DELETE CASCADE,
    PRIMARY KEY (bao_cao, zalo_id)
);
CREATE INDEX zalo_bao_cao_nguoi_zalo ON zalo_bao_cao_nguoi (zalo_id);

INSERT INTO bong_bong_tin (ung_dung, noi_dung) VALUES
    ('maintenance', 'Mới: bot Zalo tự gửi báo cáo theo lịch. Admin đặt ở Cài đặt › Cài đặt dữ liệu › Kết nối, mục G, phần Báo cáo tự gửi.');

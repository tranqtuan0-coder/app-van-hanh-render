-- Ghi Google Sheet, 6 mục người dùng chốt 28/12/2026. Chỉ THÊM cột, bảng, hàm.

-- Mục 2: việc Admin đã đồng ý ở Tool hỗ trợ thì không chờ duyệt lần nữa.
ALTER TABLE sheet_cho_ghi ADD COLUMN da_duyet_boi UUID REFERENCES users(id) ON DELETE SET NULL;

-- Mục 3: nhiều file cùng loại đang bật thì Admin chọn một file nhận dòng mới.
ALTER TABLE sheet_sources ADD COLUMN nhan_dong_moi BOOLEAN NOT NULL DEFAULT false;
CREATE UNIQUE INDEX sheet_sources_nhan_dong_moi ON sheet_sources (kind) WHERE nhan_dong_moi;

-- File nhận dòng mới: file duy nhất đang bật, hoặc file đang bật được chọn. NULL = chưa rõ.
CREATE FUNCTION nguon_nhan_dong(loai TEXT) RETURNS UUID LANGUAGE sql STABLE AS $$
    SELECT CASE WHEN count(*) = 1 THEN (array_agg(id))[1] ELSE (array_agg(id) FILTER (WHERE nhan_dong_moi))[1] END
    FROM sheet_sources WHERE kind = loai AND is_active
$$;

-- Mục 4: ID thiết bị từng thấy trên từng file, và các ID mới nghi là thiết bị cũ đổi ID.
CREATE TABLE thiet_bi_tren_sheet (
    source_id UUID NOT NULL REFERENCES sheet_sources(id) ON DELETE CASCADE,
    ma        TEXT NOT NULL,
    PRIMARY KEY (source_id, ma)
);

CREATE TABLE thiet_bi_nghi_doi (
    id         UUID        PRIMARY KEY DEFAULT gen_random_uuid(),
    source_id  UUID        NOT NULL REFERENCES sheet_sources(id) ON DELETE CASCADE,
    ma_moi     TEXT        NOT NULL,
    ten        TEXT        NOT NULL,
    ung_vien   TEXT[]      NOT NULL,
    trang_thai TEXT        NOT NULL DEFAULT 'CHO' CHECK (trang_thai IN ('CHO', 'DOI', 'MOI')),
    luc        TIMESTAMPTZ NOT NULL DEFAULT now(),
    nguoi      UUID        REFERENCES users(id) ON DELETE SET NULL,
    xong_luc   TIMESTAMPTZ,
    UNIQUE (source_id, ma_moi)
);

INSERT INTO bong_bong_tin (ung_dung, noi_dung) VALUES
    ('tool', 'Mới: đổi ID, tên thiết bị xong thì Google Sheet tự đổi theo, không phải duyệt lần nữa.'),
    ('suachua', 'Mới: chữ Bộ phận kỹ thuật gõ trên Sheet được giữ nguyên khi chưa ai thao tác trong app.');

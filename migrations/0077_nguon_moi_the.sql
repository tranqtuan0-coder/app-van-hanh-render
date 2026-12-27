-- Vật tư và mỗi thẻ tự tạo (tt<số>) có nguồn Google Sheet, khóa Google và nhóm dữ liệu riêng như Bảo trì, Năng Lượng.
-- Dòng, ảnh của từng thẻ chuyển sang bảng riêng lúc app khởi động (src/server/the_tu_tao.rs, chuyen_bang_cu).
ALTER TABLE sheet_sources DROP CONSTRAINT sheet_sources_kind_check;
ALTER TABLE sheet_sources
    ADD CONSTRAINT sheet_sources_kind_check CHECK (kind IN ('equipment', 'maintenance_log', 'repair_log', 'banquet',
        'energy_dien', 'energy_nuoc_cap', 'energy_w_cafe', 'energy_nuoc_thai', 'common_data', 'vat_tu') OR kind ~ '^tt[0-9]+$');

ALTER TABLE app_google_keys DROP CONSTRAINT app_google_keys_app_check;
ALTER TABLE app_google_keys
    ADD CONSTRAINT app_google_keys_app_check CHECK (app IN ('maintenance', 'suachua', 'events', 'hoso', 'nangluong', 'common_data', 'vattu')
        OR app ~ '^tt[0-9]+$');

-- Trước đây Vật tư và các thẻ dùng khóa của Dữ liệu chung: giữ đúng khóa đang dùng
INSERT INTO app_google_keys (app, key_id)
SELECT a.app, k.key_id
FROM app_google_keys k, (SELECT 'vattu' AS app UNION ALL SELECT 'tt' || so FROM the_tu_tao) a
WHERE k.app = 'common_data' AND k.key_id IS NOT NULL;

-- Thẻ đang đọc từ Google Sheet: link, tab, chu kỳ đã đặt thành một nguồn của thẻ
INSERT INTO sheet_sources (kind, label, sheet_id, sheet_range, header_row, sync_interval_minutes)
SELECT 'tt' || so, left(cau_hinh->>'ten', 48) || ' (tt' || so || ')', cau_hinh->'noi'->>'link',
       '''' || replace(cau_hinh->'noi'->>'tab', '''', '''''') || '''', 1,
       greatest(5, least(10080, coalesce((cau_hinh->'noi'->>'phut')::int, 60)))
FROM the_tu_tao
WHERE cau_hinh->'noi'->>'kieu' = 'doc_sheet'
  AND cau_hinh->'noi'->>'link' ~ '^[A-Za-z0-9_-]{20,100}$'
  AND length(cau_hinh->'noi'->>'tab') BETWEEN 1 AND 190
ON CONFLICT DO NOTHING;

INSERT INTO bong_bong_tin (ung_dung, noi_dung) VALUES
    ('vattu', 'Vật tư tự đồng bộ từ Google Sheet: thêm nguồn ở Cài đặt dữ liệu › Vật tư');

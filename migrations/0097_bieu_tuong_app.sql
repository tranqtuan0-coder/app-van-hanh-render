-- Biểu tượng của app khi thêm vào màn hình chính điện thoại (người dùng 31/12/2026: "Tôi muốn nó đổi được như đổi logo trong app"). Chỉ THÊM.
ALTER TABLE giao_dien ADD COLUMN bieu_tuong BYTEA, ADD COLUMN bieu_tuong_luc TIMESTAMPTZ;

INSERT INTO bong_bong_tin (ung_dung, noi_dung) VALUES
    ('maintenance', 'Mới: đổi được biểu tượng của app trên màn hình điện thoại ở Cài đặt › Cài đặt giao diện, cạnh Logo.');

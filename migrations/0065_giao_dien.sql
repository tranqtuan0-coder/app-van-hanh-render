-- Cài đặt giao diện: tên app, logo, màu chung, tên và màu từng thẻ, tên từng mục, thứ tự thẻ mặc định. Bảng chỉ có một dòng.
CREATE TABLE giao_dien (
    mot        BOOLEAN     PRIMARY KEY DEFAULT TRUE CHECK (mot),
    cau_hinh   JSONB       NOT NULL DEFAULT '{}',
    logo       BYTEA,
    logo_luc   TIMESTAMPTZ,
    updated_at TIMESTAMPTZ NOT NULL DEFAULT now()
);
INSERT INTO giao_dien DEFAULT VALUES;

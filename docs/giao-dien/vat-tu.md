# Vật tư — yêu cầu, phần đã chốt, điểm tự chọn

Người dùng 26/12/2026: "Làm 1 thẻ có tên là vật tư đi". Đã gửi 6 bản vẽ và 4 câu hỏi kèm đề xuất, người dùng trả lời "Ok" → hiểu là duyệt bản vẽ và các đề xuất **1b, 2a, 3a, 4a**.

## Đã chốt

- **1b.** Một thẻ chứa cả vật tư tiêu hao và thiết bị, dụng cụ; có ô lọc để tách.
- **2a.** Đưa dữ liệu từ Google Sheet vào một lần, sau đó làm trong app, lưu ở database. Sheet cũ giữ nguyên, app không ghi lên.
- **3a.** Số còn = lần kiểm kê gần nhất **của từng kho** + nhập − xuất sau đó, cộng các kho lại. Chưa kiểm kê lần nào thì ghi "Chưa kiểm", không ghi 0.
- **4a.** Người quản trị và Admin nhập, xuất, kiểm kê; mở cho vai trò khác ở Cài đặt.
- Màn hình: thẻ Trang chủ (Đã hết, Sắp hết, Lượt xuất), Tổng quan, Danh sách vật tư, Chi tiết, Nhập xuất, Kiểm kê. Màu `#8a5a1f`.
- Theo quy tắc chung: xóa là xóa thật, hộp hỏi ghi rõ mất bao nhiêu lượt, ảnh; bảng dài thu gọn khi mở trang; bảng nào cũng tạo được mã QR (nguồn "Vật tư › Danh sách vật tư" ở Tạo mẫu QR và Chuyển đổi dữ liệu).

## Điểm tự chọn (chờ duyệt)

1. Hết = còn 0. Sắp hết = còn bằng hoặc dưới Mức tối thiểu; vật tư không đặt mức thì không báo Sắp hết.
2. Xuất, chuyển quá số còn theo sổ của kho thì không cho lưu, nhắc kiểm kê trước. Vật tư chưa kiểm kê lần nào thì không chặn.
3. Đã kiểm kê ở một kho thì các kho khác chưa kiểm tính từ 0.
4. Giờ của một lượt là lúc bấm Lưu, không nhập lùi ngày.
5. Thêm vật tư để trống mã thì app đặt VT-0001, VT-0002… Điền Số đang có thì ghi thành một lần kiểm kê.
6. Sửa, xóa vật tư, xóa một lượt, thêm và đổi tên kho: Người quản trị trở lên. Kho đã có lượt ghi thì không xóa được.
7. Dùng cho: gợi ý phiếu sửa đang mở (người xem được MAINTENANCE REQUIRED), gõ tay được.
8. Ảnh: mỗi vật tư 1 ảnh, mỗi lượt tối đa 4 ảnh, lưu trong database.
9. Trang Kiểm kê liệt kê vật tư đang có số ở kho đó; vật tư khác thì bấm "+ Kiểm kê". Tháng cũ chỉ xem.
10. Tình trạng khi kiểm kê: Đang lưu kho, Đang sử dụng, Hư hỏng (theo bảng cũ).
11. Đưa từ Google Sheet: chỉ Admin, xem trước rồi mới ghi, làm lại không ghi trùng. Mã đã có trong app thì giữ nguyên. Dòng thiếu mã, số, kho, ngày thì không đưa vào và ghi rõ số dòng. Mã có hai tên: Admin tick mã nào là cùng một món. Mã không tick, hoặc cùng ngày cùng kho ghi hai số khác nhau ở lượt mới nhất, thì cả mã để Chưa kiểm (không cộng thiếu).
12. Bong bóng thông báo đếm lượt nhập, xuất, kiểm kê mới của người khác.

## Trong code

`src/vat_tu/` (`api.rs`, `logic.rs`, `server/`, `giao_dien/`), `src/home/card_vat_tu.rs`, nhóm database `vat_tu` (`migrations_nhom/vat_tu/`), quyền `vattu.*` ở `src/apps.rs`. Số còn không lưu thành cột mà tính từ các lượt (`SO_CON` ở `server/doc.rs`). Ranh giới gói: `tests/vat_tu_isolation.rs`.

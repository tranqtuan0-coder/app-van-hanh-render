# Đối chiếu mục chốt với code (29/12/2026)

> Người dùng 29/12/2026: "Tôi đang nghi ngờ phiên làm việc này đã bỏ đi bước đọc lại yêu cầu đã chốt. Tất cả các yêu cầu tôi chốt đều bị tự ý thay đổi."
>
> Cách đối chiếu: đọc các dòng "chốt" trong `docs/giao-dien/*.md`, tìm phần code tương ứng rồi so. Mục nào chỉ đọc code thì ghi "đọc code"; chưa so thì nằm ở phần 4.

## 1. Làm sai mục chốt, đã sửa lại

| # | Mục chốt | Code đã làm sai | Sửa |
|---|---|---|---|
| 1 | Ứng dụng chỉ đọc database, không đọc thẳng Google Sheet khi người dùng thao tác (`quan-tri.md`, nhắc lại 29/12) | Form QR, nguồn ngoài của Báo cáo, Hồ sơ, Hướng dẫn vận hành, ô Hồ sơ ở Trang chủ đọc thẳng Sheet | Đọc bản trong database của đúng nhóm; Sheet chỉ mở khi kiểm tra, đồng bộ, hoặc khi app ghi |
| 2 | Form tự tạo: người tạo phải tự chọn đăng nhập, chưa chọn thì không lưu được (17/12, 24/12) | L068 tự đặt "phải đăng nhập" | Chọn ngay lúc lưu form; chưa chọn thì nút Lưu mờ; "Không cần" phải tick cảnh báo |
| 3 | Vật tư có 2 mục nguồn: Danh sách, Kiểm kê (29/12) | Tự thêm nhóm thứ ba "Nhập, xuất" | Đúng 2 mục |
| 4 | Mọi chỗ có nút đồng bộ có "Kiểm tra dữ liệu"; nút đồng bộ mờ tới khi thấy có nội dung mới (21/12) | Hồ sơ, Google Sheet của mã QR và báo cáo, thẻ tự tạo: nút luôn sáng, không có nút kiểm tra | Thêm "Kiểm tra dữ liệu"; "Đồng bộ ngay" của thẻ tự tạo đổi thành "Đồng bộ sheet" |
| 5 | Mọi nút Lưu chỉ sáng khi có thay đổi (21/12) | Luôn sáng ở: sửa vật tư, sửa phiếu nhập xuất, đổi tên kho, sửa lần bảo trì, sửa lần sửa chữa, sửa mục Dữ liệu chung, sửa dòng và sửa thẻ tự tạo, sửa mẫu QR, sửa form QR | Mờ khi chưa đổi gì |
| 6 | Bộ lọc có điều kiện ở mọi trang (17/12) | Vật tư (danh sách, nhập xuất), Hồ sơ, Hướng dẫn vận hành, hạng mục của MAINTENANCE REQUIRED, lịch sử mã QR, lịch sử Chuyển đổi dữ liệu, Dữ liệu chung: ô lọc hiện mọi giá trị | Mỗi ô chỉ còn giá trị có dữ liệu theo các ô khác |
| 7 | Cố định tiêu đề khi cuộn ở mọi trang có bảng (20/12) | Vật tư (4 trang), thẻ tự tạo không cố định | Cố định khối đầu trang và hàng tiêu đề cột |

## 2. Đúng mục chốt

| Mục chốt | Kiểm bằng |
|---|---|
| Phiên đăng nhập 7 ngày tính từ lần dùng gần nhất | đọc code `auth/session.rs`, `auth/middleware.rs` |
| Thời gian chờ database mặc định 15 giây, 5 đến 120 | test `databases/store_tests.rs` |
| App chỉ thêm dòng, không thêm cột, không thêm tab trên Sheet | đọc code: mọi lệnh gửi Google chỉ có `ROWS`, không có `addSheet`, không có `COLUMNS` |
| Hai dòng Sheet trùng ID thì không nhận dòng nào (3a) | đọc code `sheet_sync/parse.rs` |
| ID bị sửa trên Sheet thì chờ Admin trả lời (4a, 28/12) | đọc code `sheet_sync/db.rs` |
| Bỏ "Tiếp tục sửa" (F9) | test của Sửa chữa |
| Nhãn "Chờ nhà thầu" | đọc code |
| Quyền "Xuất file (CSV/Excel)" ở từng thẻ (E1) | đọc code `apps.rs` |
| "7 ngày tới" = hôm nay đến hôm nay + 6 | đọc code `maintenance_overview.rs` |
| Tab Kết nối chỉ Admin gốc; `.env` 3 biến | đọc code `api/auth.rs`, `.env.example` |
| Năng Lượng không có nút xóa ngày (3b) | đọc code |
| Thứ tự trang Năng Lượng: Điện, Nước thủy cục, Điện W Cafe, Nước thải | đọc code `nang_luong/cot.rs` |
| Bộ lọc có điều kiện: Danh sách thiết bị, Kế hoạch năm, Lịch sử bảo trì, Lịch sử sửa chữa, Nhật ký thay đổi, Người dùng, danh sách mã QR | đọc code, test |
| Khung bảng dài mở ra thì thu gọn | đọc code; phần hướng dẫn của Chuyển đổi dữ liệu và khung đầu ở Tổng quan thẻ tự tạo đang mở sẵn |

## 3. Chưa rõ, chưa đổi

- Mã QR › "Đọc lại nguồn" và Tool hỗ trợ › "Đồng bộ lại": hai nút này cũng lấy dữ liệu từ nguồn vào app nhưng tên khác "Đồng bộ app" và không có "Kiểm tra dữ liệu". "Đồng bộ lại" có bước xem trước. "Đọc lại nguồn" dùng được cả khi nguồn là database.

## 4. Đã thử trên trình duyệt (29/12/2026)

Tắt hẳn Google: Trang chủ, Tổng quan Hồ sơ, Danh sách hồ sơ vẫn đủ số. Hồ sơ: "Đồng bộ app" mờ, bấm "Kiểm tra dữ liệu" báo "Không có gì mới" thì vẫn mờ, thêm một dòng trên Sheet thì sáng. Form QR: chưa chọn đăng nhập thì không lưu được, bấm Hủy ở cảnh báo "Không cần" vẫn không lưu được. Vật tư: chọn Hết thì ô Nhóm chỉ còn nhóm có vật tư hết. Nút Lưu ở sửa vật tư, sửa lần bảo trì, sửa lần sửa chữa, sửa thẻ, sửa mẫu QR: mờ khi chưa đổi.

Chưa thử trên trình duyệt: sửa phiếu nhập xuất, đổi tên kho, sửa mục Dữ liệu chung, sửa dòng của thẻ tự tạo, sửa form QR.

## 5. Chưa so

Bố cục từng màn hình theo bản vẽ (vị trí, chữ, màu từng ô) của Bảo trì, MAINTENANCE REQUIRED, Lịch tiệc, Hồ sơ, Năng Lượng, Quản trị: lần này chỉ so quy tắc chạy, chưa so lại từng khung vẽ.

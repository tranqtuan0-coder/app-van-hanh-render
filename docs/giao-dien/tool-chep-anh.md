# Tool chép ảnh vào trong ô (Tool hỗ trợ)

**Yêu cầu (người dùng, 25/12/2026):** "Tạo 1 tool chèn ảnh từ nơi này sang nơi khác. Đặc biệt có chèn sang xlsm dưới dạng google sheet. Ảnh chèn được là ảnh chèn trong ô. Không phải link."

## Trạng thái: chưa viết code, chờ kết quả mở file thử

- File thử `.xlsm` không macro, 3 ảnh dạng "Place in Cell" của Excel, đã gửi người dùng 25/12/2026. Người dùng tải lên Google Drive, mở bằng Google Sheet, xem C2:C4 có hiện ảnh không.
- **Hiện ảnh:** app tải file `.xlsm` từ Drive, ghi ảnh vào ô, giữ nguyên macro, đưa lên lại đúng file đó.
- **Không hiện:** phải chọn cách khác, hỏi lại người dùng.

## Chưa xác minh

- Google Sheet có hiện ảnh trong ô của file `.xlsm` hay không.
- Khóa Google (Service Account) có ghi đè được file `.xlsm` do người khác tạo khi được cấp quyền Người chỉnh sửa hay không.
- Google Sheets API không đặt được ảnh trong ô ngoài công thức `=IMAGE(link)`, và không đọc, ghi được file `.xlsm` đang mở ở chế độ Office.

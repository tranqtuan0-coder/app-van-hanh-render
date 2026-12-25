# Tool chép ảnh vào trong ô (Tool hỗ trợ)

**Yêu cầu (người dùng, 25/12/2026):** "Tạo 1 tool chèn ảnh từ nơi này sang nơi khác. Đặc biệt có chèn sang xlsm dưới dạng google sheet. Ảnh chèn được là ảnh chèn trong ô. Không phải link."

**Bổ sung (người dùng, 25/12/2026):** "làm trực tiếp trên google sheet luôn"; "đây là thêm 1 dạng chèn ảnh. chứ không phải chèn có mỗi dạng này". Ảnh chụp kèm theo: file nhãn **.XLSX** mở bằng Google Sheet (file Excel nằm trên Drive, không phải Google Sheet gốc).

Các dạng nơi nhận ảnh:

1. File `.xlsx` trên Drive, mở bằng Google Sheet (dạng người dùng gửi ảnh chụp). Người dùng làm ngay với file đó, không tải về rồi tải lên tay.
2. File `.xlsm` trên Drive, giữ macro.
3. Google Sheet gốc.
4. File Excel trên máy.

## Trạng thái: chưa viết code, đang tìm cách chèn trực tiếp

- **Đã thử (người dùng, 25/12/2026):** mở file thử có 3 ảnh dạng "Place in Cell" của Excel bằng Google Sheet: các ô hiện lỗi `#VALUE!`. Vậy **không làm** cách sửa file rồi đưa lên lại cho dạng 1, 2.
- **Yêu cầu (người dùng, 25/12/2026):** "không. làm trực tiếp": chèn thẳng vào ô trên file đang mở bằng Google Sheet.

## Kết quả tra cứu (25/12/2026)

Trang tài liệu của Google không mở được từ máy viết code (mạng chặn), nên các ý dưới lấy từ kết quả tìm kiếm, **chưa chạy thử**.

- Key JSON chỉ cấp quyền vào file. File `.xlsx` đã chia sẻ cho key vẫn báo lỗi "This operation is not supported for this document" khi gọi Google Sheets API: <https://github.com/burnash/gspread/issues/732>.
- Google Sheets API không chèn được ảnh vào trong ô, chỉ có công thức `=IMAGE(link)`: <https://docs.uipath.com/activities/other/latest/productivity/google-workspace-sheets-insert-image-write-cell.md>.
- Google Apps Script có `newCellImage()`, nhận cả ảnh dạng dữ liệu, không cần link: <https://gist.github.com/tanaikech/7ecb785ab9d4418d0c48ea853df8d1c8>. Tác giả lưu ý một ô chứa tối đa 50.000 ký tự nên phải nén ảnh.

## Đề xuất (chờ người dùng chốt)

App gửi ảnh cho một đoạn Apps Script của người dùng, đoạn này đặt ảnh vào ô. File `.xlsx` phải lưu thành Google Sheet một lần (file mới, link mới).

## Chưa xác minh

- Apps Script có mở được file còn nhãn `.xlsx` hay không.
- Ảnh nén tới mức nào thì đặt được vào ô, còn rõ không.
- File `.xlsm` lưu thành Google Sheet thì macro có còn dùng được không.

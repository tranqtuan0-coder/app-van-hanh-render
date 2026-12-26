# Tool chép ảnh vào trong ô (Tool hỗ trợ)

**Yêu cầu (người dùng, 25/12/2026):** "Tạo 1 tool chèn ảnh từ nơi này sang nơi khác. Đặc biệt có chèn sang xlsm dưới dạng google sheet. Ảnh chèn được là ảnh chèn trong ô. Không phải link."

**Bổ sung (người dùng, 25/12/2026):** "làm trực tiếp trên google sheet luôn"; "đây là thêm 1 dạng chèn ảnh. chứ không phải chèn có mỗi dạng này". Ảnh chụp kèm theo: file nhãn **.XLSX** mở bằng Google Sheet (file Excel nằm trên Drive, không phải Google Sheet gốc).

Các dạng nơi nhận ảnh:

1. File `.xlsx` trên Drive, mở bằng Google Sheet (dạng người dùng gửi ảnh chụp). Người dùng làm ngay với file đó, không tải về rồi tải lên tay.
2. File `.xlsm` trên Drive, giữ macro.
3. Google Sheet gốc.
4. File Excel trên máy.

## Trạng thái: có code (26/12/2026), tên trong app "Chèn ảnh vào ô", `/tool/chen-anh`

Bản vẽ được duyệt 25/12/2026: "ok. lầm đi. nhớ kiểmtra nhiều file để có kết quả chính xác". Quyền `tool.anh`, mặc định chỉ Admin. Code: `src/server/chen_anh/`, `src/tool/ghep_anh.rs`, `src/tool/giao_dien/chen_anh/`, `migrations/0067_chen_anh.sql`.

Người dùng chốt:

- "chèn vừa trong ô.ảnh luôn nằm giữa, không lệch trái, lệch phải, trên dưới"; áp dụng cho mọi file, mọi dạng ô.
- Chọn cột điền ảnh; ghép theo ID, tên, thời gian chụp (dùng nhiều căn cứ thì phải đúng tất cả).
- "tôi đã nói là tôi không muốn thay đổi link": ghi thẳng vào chính file đó, kể cả Google Sheet không có nhãn .XLSX, .XLSM.
- "chèn phải đúng dòng, đúng cột. chèn sai là hỏng dữ liệu" (26/12/2026).

Chống chèn sai:

- Chỉ tự ghép khi rõ ràng: `TB-1` không khớp `TB-1-12`, "Bơm nước" không khớp "Bơm nước thải", sai dấu không khớp. Hai dòng cùng hợp, hay chỉ gần giống, thì ghi lý do và để người dùng chọn ô.
- Theo giờ: chỉ nhận dòng gần nhất trong mức lệch tối đa; dòng đó có ảnh khác thì không đẩy sang dòng kế.
- Trước khi ghi, app đọc lại file mới và so với file gốc (`viec::soat`): từng ảnh đúng ô, ảnh cũ còn đủ, giá trị và công thức mọi ô y nguyên. Sai một chỗ thì không ghi.
- File trên Drive bị sửa sau lúc mở thì không ghi, bắt mở lại.
- Giữ file gốc 30 ngày, có "Trả lại như cũ".
- Google Sheet đang nối với app thì từ chối.

Điểm tự chọn: ô đã có ảnh thì bỏ qua; ô được canh giữa; tối đa 200 ảnh mỗi lần, file 20 MB, cạnh dài của ảnh 1000 điểm ảnh; file và ảnh tạm giữ 1 ngày.

Đã kiểm (26/12/2026): 189 file Excel lấy từ bộ thử của 4 thư viện và file thử. Chèn được 185; 4 file báo lỗi và không ghi. Ghép theo mã 1.055 ảnh trên 156 trang, đọc lại bằng thư viện khác (openpyxl): không ảnh nào sai dòng, sai cột (51 chỗ chỉ khác cách viết giá trị: ngày, true/True, tên lỗi; và 1 ô gộp). Trên trình duyệt với máy Google giả: ghi, mất mạng, xung đột, trả lại, Google Sheet, thư mục ảnh, ảnh từ file Excel khác.

## Nhật ký tìm cách làm (trước khi có code)

- **Đã thử (người dùng, 25/12/2026):** mở file thử có 3 ảnh dạng "Place in Cell" của Excel bằng Google Sheet: các ô hiện lỗi `#VALUE!`. Vậy **không làm** cách sửa file rồi đưa lên lại cho dạng 1, 2.
- **Yêu cầu (người dùng, 25/12/2026):** "không. làm trực tiếp": chèn thẳng vào ô trên file đang mở bằng Google Sheet.

## Kết quả tra cứu (25/12/2026)

Trang tài liệu của Google không mở được từ máy viết code (mạng chặn), nên các ý dưới lấy từ kết quả tìm kiếm, **chưa chạy thử**.

- Key JSON chỉ cấp quyền vào file. File `.xlsx` đã chia sẻ cho key vẫn báo lỗi "This operation is not supported for this document" khi gọi Google Sheets API: <https://github.com/burnash/gspread/issues/732>.
- Google Sheets API không chèn được ảnh vào trong ô, chỉ có công thức `=IMAGE(link)`: <https://docs.uipath.com/activities/other/latest/productivity/google-workspace-sheets-insert-image-write-cell.md>.
- Google Apps Script có `newCellImage()`, nhận cả ảnh dạng dữ liệu, không cần link: <https://gist.github.com/tanaikech/7ecb785ab9d4418d0c48ea853df8d1c8>. Tác giả lưu ý một ô chứa tối đa 50.000 ký tự nên phải nén ảnh.

## Hướng đã bỏ (người dùng, 25/12/2026: "không. tôi không muốn")

Lưu file `.xlsx` thành Google Sheet và dùng thêm Apps Script để đặt ảnh vào ô. Không đề xuất lại.

## Thử lần 2 (người dùng, 25/12/2026: "nghiên cứu tiếp. tìm cách")

Đã gửi file `thu-anh-2.xlsx`, chờ kết quả khi mở bằng Google Sheet:

| Ô | Cách gắn ảnh | Nếu hiện ảnh |
|---|---|---|
| C2, C3 | Ảnh khóa vào ô (`twoCellAnchor`, `editAs="twoCell"`). Đây là ảnh nằm gọn trong khung ô, **không phải** giá trị của ô | Chỉ dùng khi người dùng chấp nhận kiểu này |
| C4 | Ảnh trong ô kiểu WPS (`DISPIMG`, `xl/cellimages.xml`) | App ghi được ảnh trong ô thật |
| C5 | Ô trống, người dùng bấm Chèn > Hình ảnh > Chèn hình ảnh vào ô | File tải về cho biết Google tự lưu ảnh trong ô ra sao; app ghi theo đúng dạng đó, hoặc tiện ích trên Chrome bấm menu này thay người dùng |

## Kết quả: Google chèn được ảnh vào ô của file `.XLSM` (ảnh chụp của người dùng, 25/12/2026)

- File nhãn `.XLSM` mở bằng Google Sheet: menu **Chèn > Hình ảnh > Chèn hình ảnh trong ô** dùng được, ảnh hiện trong ô C5, công thức ở ô khác vẫn chạy.
- Nguồn ảnh trong hộp chèn: đường liên kết, Google Drive, Google Hình ảnh, tải lên từ máy, webcam.
- Cùng file đó, ảnh ghi theo kiểu "Place in Cell" của Excel (C4) vẫn hiện `#VALUE!`. Vậy Google lưu ảnh trong ô theo dạng khác của Excel.
- **Bước tiếp:** xin file sau khi chèn, tải về từ Drive, để xem Google lưu ảnh ra sao.
  - Ảnh nằm trong file: app ghi theo đúng dạng đó.
  - Không có trong file: làm tiện ích Chrome bấm menu chèn thay người dùng, lần lượt từng ô.

## File `.xlsm` tải về sau khi Google chèn ảnh trong ô (đọc 25/12/2026)

- Ảnh có trong file (`xl/media/image1.jpg`, 600×451), gắn bằng `xdr:oneCellAnchor` ở đúng góc trên trái ô C5 (`colOff=0`, `rowOff=0`), cao 127 điểm ảnh bằng chiều cao dòng. Ô C5 trống.
- Đây là dạng ảnh đè lên ô của Excel. Không thấy dấu nào ghi "trong ô", kể cả ở phần riêng của Google (`xl/metadata`, dạng protobuf, chỉ có múi giờ, phông mặc định, mã tài liệu; mã kiểm = SHA-256 dạng base64).
- Google ghi lại toàn bộ file: bỏ `xl/richData`, `xl/metadata.xml` của Excel.
- **Bước tiếp:** đã gửi `thu-anh-3.xlsx` ghi đúng dạng này để xem Google mở ra thành ảnh trong ô hay ảnh đè lên ô.

## Kết quả lần 4 (ảnh chụp của người dùng, 25/12/2026)

`thu-anh-4.xlsm`: lấy file Google đã lưu, thêm 3 ảnh ở C2:C4 đúng dạng `oneCellAnchor` nói trên, bỏ `xl/metadata`. Mở bằng Google Sheet hiện đủ 4 ảnh, nằm gọn trong ô, nhãn vẫn `.XLSM`, công thức vẫn đúng. Vậy **app ghi ảnh vào file rồi đưa lên Drive thì Google hiện được**.

Ảnh chụp tiếp theo: chọn C3 thì viền xanh chạy đủ quanh ô, không có chấm kéo quanh ảnh, giống lúc chọn C5 có ảnh do Google tự chèn trong ô. **[Suy luận]** Google nhận lại là ảnh trong ô.

## Hướng làm (người dùng, 25/12/2026)

"tôi đây là muốn làm tool trực tiếp trong web app này. chứ không phải tiện ích chrome". App đọc file trên Drive, ghi ảnh vào file theo dạng trên, đưa lên lại đúng file cũ. Bản vẽ 4 bước đã gửi, chờ duyệt: Chèn vào đâu, Lấy ảnh ở đâu, Ghép ảnh với ô, Xem trước và ghi.

## Chưa xác minh

- Chưa chạy với Google thật: cách ghi đè file bằng khóa của app, và ảnh nằm giữa ô (có khoảng lệch) có còn được Google coi là ảnh trong ô hay không, nhất là ở ô gộp.
- Google Sheet không nhãn: ghi đè bằng nội dung Excel giữ nguyên ID theo người dùng khác kể (<https://groups.google.com/g/google-apps-script-community/c/9xlbFfROccE>), không có tài liệu chính thức. Apps Script, bộ lọc, ô khóa, ghi chú có thể mất. App cảnh báo trước khi ghi.

- Key JSON của app có đọc và ghi đè được file `.xlsx`, `.xlsm` trên Drive của người dùng hay không.
- Macro của file `.xlsm` còn nguyên sau khi app ghi ảnh hay không (file thử không có macro).
- Đưa file mới lên trong lúc có người đang mở file bằng Google Sheet thì sửa đổi của họ có mất hay không.
- Mở bằng Excel, ảnh là ảnh đè lên ô.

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
- Google Sheet đang nối với app thì từ chối (riêng Sheet MAINTENANCE REQUIRED có lượt app tự đặt, xem cuối file).

Điểm tự chọn: ô đã có ảnh thì bỏ qua; ô được canh giữa; mỗi lượt ghi tối đa 1.000 ảnh, tổng ảnh 25 MB, file 40 MB; file và ảnh tạm giữ 1 ngày. Cạnh dài của ảnh theo số ảnh trong lượt: tới 100 ảnh 1.000 điểm ảnh, tới 200 ảnh 800, tới 500 ảnh 500, nhiều hơn 320.

Đã kiểm (26/12/2026): 189 file Excel lấy từ bộ thử của 4 thư viện và file thử. Chèn được 185; 4 file báo lỗi và không ghi. Ghép theo mã 1.055 ảnh trên 156 trang, đọc lại bằng thư viện khác (openpyxl): không ảnh nào sai dòng, sai cột (51 chỗ chỉ khác cách viết giá trị: ngày, true/True, tên lỗi; và 1 ô gộp). Trên trình duyệt với máy Google giả: ghi, mất mạng, xung đột, trả lại, Google Sheet, thư mục ảnh, ảnh từ file Excel khác.

## Hơn 200 ảnh, link ảnh có sẵn (người dùng, 26/12/2026)

"ảnh chỉ lấy được 200 ảnh. nếu số lương thiết bị cần trên 200 ảnh thì sao. một số file có sẵn link ảnh thì lại không nhận được. phải là file ảnh. mà file ảnh không có tên thì làm sao biết ảnh nào thuộc tên nào"

- **Hơn 200 ảnh:** một lượt ghi tới 1.000 ảnh. Nhiều hơn thì app nhớ phần còn lại: chèn xong lượt đầu, bấm Quay lại rồi **Lấy tiếp**. Thư mục Drive đọc tới 5.000 ảnh.
- **Nguồn "Link ảnh có trong bảng":** chọn cột có link của chính file ở bước 1. Ảnh vào đúng dòng có link đó, không cần tên. Người dùng vẫn đổi ô được ở bước 3.
- **Nguồn "Trong một file bảng khác":** file Excel trong máy, hoặc link file Excel, Google Sheet trên Drive (chỉ cần quyền Người xem). Lấy ảnh hoặc link ảnh; ảnh mang tên theo cột người dùng chọn (ID, tên), rồi ghép theo tên đó.
- Link nhận được: chữ trong ô, liên kết gắn vào ô, công thức `IMAGE("…")`, `HYPERLINK("…")` viết link thẳng. Link ghép từ ô khác (`"https://…"&A2`) thì không lấy. Ô có nhiều link thì lấy link đầu và báo số ô như vậy.
- Link Google Drive đọc bằng khóa của app, nên ảnh phải được chia sẻ cho email của khóa. Link web khác tải thẳng; trỏ vào mạng nội bộ thì từ chối (`security::is_internal_ip`).
- Ảnh không lấy được: ghi rõ ô nào, vì sao.

Code: `src/server/chen_anh/link.rs`, `doc_bang::o_co_link`, `giao_dien/chen_anh/lay_anh.rs` (`TuBang`), `migrations/0072_chen_anh_link.sql`.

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

## Ảnh phải đúng thiết bị (người dùng, 26/12/2026)

"ảnh chèn thì được rồi. nhưng tên loại này, ảnh loại kia"

- Không thấy cột ID, tên trong bảng: mặc định là **Tự chọn từng ô**, không tự xếp lần lượt nữa.
- **Lần lượt từ trên xuống** chỉ xếp theo thứ tự, app không biết ảnh của thiết bị nào. Muốn ghi phải tích ô xác nhận đã xem từng dòng; đổi lựa chọn hoặc thêm ảnh thì phải tích lại.
- Xếp lần lượt mà tên ảnh trùng ID, tên của dòng khác (hoặc chỉ gần giống): **không chèn**, báo "Tên ảnh là của dòng 5, không phải dòng 6".
- Ảnh trong file nguồn nằm vắt qua hai dòng: không đặt tên theo dòng nào, không tự ghép, người dùng chọn ô (`AnhCo::vat`).
- [Chưa xác minh] trường hợp cụ thể người dùng gặp thuộc cách nào; ba điểm trên là các đường có thể gây sai tìm thấy trong code.

## Ô dán link nhận cả link ảnh (người dùng, 26/12/2026)

"Lúc nãy a lấy link tool không nhận"

- Ô **Link thư mục, link ảnh** (trước là "Thư mục Google Drive", chỉ nhận thư mục) nhận: link thư mục Drive, link một ảnh trên Drive, link ảnh trên web. Mỗi lần tối đa 100 link; nhiều hơn thì dùng cột link trong bảng.
- Dán nhầm link file bảng thì báo đúng chỗ cần chọn. Link rút gọn dẫn về ảnh trên Drive thì đọc bằng khóa của app.
- [Chưa xác minh] link người dùng đã dán là loại nào.

## Tên ảnh của AppSheet, dòng gợi ý (người dùng 26/12/2026: "nếu gợi ý được thì mở ô dòng đó phải nằm đầu tiên")

- Tên `mã.TÊN CỘT.6 số.jpg` là tên AppSheet đặt: phần đầu là mã, trùng trọn với ID của một dòng thì ảnh vào dòng đó. Hai ảnh cùng mã thì để người dùng chọn.
- Bảng có cột ghi tên file ảnh thì dòng ghi đúng tên file được ưu tiên hơn mã trong tên ảnh. Dòng trùng mã nhưng ghi file khác thì không tự chèn.
- Bảng Chọn ô: các dòng gợi ý đứng đầu, nền xanh, nhãn "Gợi ý"; sau đó mới tới các dòng còn lại.

## Bước 2 có ô dán link và chọn sheet (người dùng 26/12/2026: "chỗ chèn link và tab chọn đâu")

Mục "Link ảnh có trong bảng" luôn hiện: ô dán link file (bỏ trống = file ở bước 1), các sheet để bấm, ô dán link thư mục Drive chứa ảnh. Cùng file và cùng sheet với bước 1 thì ảnh vào đúng dòng có link; file khác hoặc sheet khác thì ghép theo ID, tên ở bước 3.

## Ảnh của AppSheet, chọn sheet (người dùng, 26/12/2026)

"links anh này cũng là 1 dạng. rôid file có nhiều sheet thì làm sao chọn đúng sheet mà chèn."

- Cột ghi **đường dẫn file ảnh** ("ẢNH DỤNG CỤ/AT00002.LINK HINH.022202.jpg"): dán link thư mục Drive chứa ảnh (hoặc thư mục cha), app tìm theo tên file ghi ở chính dòng đó, ảnh vào đúng dòng đó. **Không ghép theo ID trong tên ảnh**: trong file thật tên ảnh có khi khác ID của dòng. Hai file cùng tên thì không chọn, báo ở danh sách ảnh không lấy được.
- **Link AppSheet** (`appsheet.com/image/getimageurl?…&fileName=…`): tải thẳng; không tải được thì dán thêm link thư mục Drive, app lấy tên file ở phần `fileName`. [Chưa xác minh] link AppSheet thật có tải được khi chưa đăng nhập hay không.
- File nhiều sheet: hiện tên mọi sheet, **phải bấm chọn**, không tự lấy sheet đầu. Tên sheet và cột hiện ở phần Xem trước và ở hộp xác nhận trước khi ghi.
- Cột tiêu đề có chữ link, url, đường dẫn thì không được đoán làm cột nhận ảnh.

## Nhiều file, nhiều sheet một lượt (26/12/2026)

"Việc nhiều tab áp dụng cho nhiều file nhiều nội dung khác nhau … Đây là điều kiện đầu tiên của tất cả file dạng bảng".

- Bước 1: dán nhiều link (mỗi link một dòng) hoặc chọn nhiều file trong máy, mỗi file bấm một hay nhiều sheet. Mỗi sheet có dòng tiêu đề và cột nhận ảnh riêng. Link không mở được thì ở lại trong ô kèm lý do.
- Nguồn "Link ảnh có trong bảng": mỗi sheet một khung, nút **Lấy ảnh cho cả N sheet**.
- Mỗi file ghi một lần cho mọi sheet, một dòng Lịch sử, một nút Trả lại như cũ. Một sheet soát lại thấy sai thì cả file đó không ghi.
- **Bộ nhớ (`viec::xin_cho`):** tổng file đang mở của mọi người tối đa 48 MB cùng lúc; file nhỏ chạy song song, file lớn xếp hàng. Đo 26/12/2026 (bản dựng thử, một lần đo mỗi mục): mở 4 file 38 MB cùng lúc trước khi sửa cao nhất 719 MB, sau khi sửa 239–324 MB; đọc sheet và link của 4 file cùng lúc 333 MB; chèn ảnh vào file 38 MB 361 MB. Chưa đo trên Render.

Điểm tự chọn (chờ duyệt): mỗi lượt tối đa 10 file · ảnh hợp ở nhiều sheet thì để người dùng chọn ô, trừ khi chọn "Chèn vào tất cả" · Lần lượt từ trên xuống thì hết sheet này sang sheet kế · 1.000 ảnh, 25 MB tính cho từng file.

Đã kiểm trên trình duyệt với Google giả: 2 file, 3 sheet, 30 ảnh; đọc lại file bằng openpyxl, ảnh nào cũng đúng dòng, đúng cột. Lấy theo cột link: 21 ảnh, đúng cả.

## App tự đặt ảnh phiếu sửa chữa (28/12/2026)

Yêu cầu: hai cột HÌNH ẢNH TTB và HÌNH ẢNH HOÀN THÀNH của Sheet MAINTENANCE REQUIRED có ảnh nằm trong ô thay cho link; dùng lại code tool này, không tạo file hay tab mới, không Apps Script.

- Bật ở Cài đặt dữ liệu › MAINTENANCE REQUIRED › "Ảnh nằm trong ô của Sheet, thay cho link" (chỉ Admin).
- Mỗi lượt: đọc Sheet tìm ô → tải ảnh từ Drive, ghép tối đa 4 ảnh thành một → lấy bản Excel, đặt ảnh, soát như khi bấm tay → ghi đè chính Sheet đó (link giữ nguyên) → đọc lại, ô nào khác trước thì app tự tắt mục này và báo Admin.
- Chỉ thay link do app ghi. Ô đã có ảnh khác: giữ nguyên. Ô có chữ riêng hoặc đang ẩn: giữ nguyên, ảnh ghi link. Dòng không khớp phiếu: không đụng.
- Đặt chưa được thì lần ghi Sheet kế tiếp ghi link, lượt sau thử lại.
- File gốc trước mỗi lượt nằm trong Lịch sử của tool, tên người chèn "App tự động", có Trả lại như cũ (chỉ Admin thấy). Trả lại xong app tự tắt mục này và ghi link cho các ảnh vừa rút khỏi ô.
- Sheet này còn là nguồn đồng bộ khác của app thì app từ chối (ghi lại cả file làm đổi mã tab).
- Code: `src/server/anh_trong_o.rs` (điều phối), `src/sua_chua/server/anh_trong_o.rs` (ô nào, ảnh nào), `src/server/chen_anh/tu_dong.rs` và `viec.rs::chen_tu_dong` (đặt vào file).

Điểm tự chọn, người dùng chưa duyệt: mặc định tắt; ảnh thu còn cạnh dài 640 điểm ảnh; dòng có ảnh cao ít nhất 90 pt; 15 phút một lượt, lỗi thì 60 phút; 60 ô mỗi lượt, phiếu mới trước; giữ 3 file gốc gần nhất; chỉ tự ghi khi Sheet không ai sửa trong 2 phút (bấm "Đưa ảnh vào ô ngay" thì không chờ); dừng khi file vượt 8 MB.

[Chưa xác minh] trên Google thật: liên kết Google Form, bộ lọc, vùng khóa, ghi chú còn giữ sau khi ghi đè hay không; chữ người khác gõ đúng lúc ghi có thể mất.

# Tool hỗ trợ (Dữ liệu chung, Chuyển đổi dữ liệu: có code; Tạo mã QR code: có code đợt 1, nhánh `tool-qr`, chờ duyệt)

> Các ý dưới đây chốt ngày 17/12/2026. Code đợt 1 của Tạo mã QR code viết ngày 24/12/2026 sau khi người dùng yêu cầu chạy các task còn lại; xem mục "Tạo mã QR code: code đợt 1".

## Quy tắc chung cho mọi tool (chốt 17/12/2026)

Khi người dùng nói "tạo tool", mặc định tool đó có đủ 3 bước, không cần nhắc lại:
1. **Kiểm tra dữ liệu:** mọi nguồn đọc và nơi ghi đều phải kiểm tra đạt trước.
2. **Hiện mẫu sau khi chọn:** chọn xong là hiện ngay bản xem trước kết quả.
3. **Đồng ý mẫu rồi mới làm đồng loạt:** người dùng xác nhận mẫu thì mới thực hiện cho toàn bộ dữ liệu.

## Đã chốt

- **Không có thẻ ở trang chủ.** Tool hỗ trợ chỉ nằm ở menu trái. Chỉ ai được cấp quyền mới thấy.
- **Chỉ có trên máy tính.** Điện thoại không hiện mục Tool hỗ trợ (cả menu lẫn các trang tạo mẫu, danh sách mã, in tem, lịch sử), vì khi làm cần so nhiều nội dung.
- **Tool hỗ trợ chứa nhiều tool.** Mỗi tool là một **mục con trong menu trái** dưới Tool hỗ trợ. Sắp xếp (chốt 17/12/2026):
  - Tool hỗ trợ › **Chuyển đổi dữ liệu** (xem mục cùng tên ở cuối file; thay cho "Dữ liệu chung", 23/12/2026)
  - Tool hỗ trợ › **Tạo mã QR code**
    1. **Tạo mã QR code:** tạo / sửa mẫu, tạo form, danh sách mã, in tem, tải ảnh.
    2. **Lịch sử mã đã tạo:** 3 tab Tạo tool / Quét mã / In tem – tải ảnh.
  - Tool hỗ trợ › **Chèn ảnh vào ô** (26/12/2026, xem `tool-chep-anh.md`)
- **Mẫu QR = nguồn mã + các form đích.** Nội dung không cố định; người dùng tự tạo nhiều mẫu khác nhau.
  1. **Chọn nguồn mã ngay trong Tool hỗ trợ** (không qua Quản trị). Loại nguồn: **Database** (database → bảng) hoặc **Google Sheet** (link + khóa, rồi trang tính). Bấm **Kiểm tra nguồn** thì app tự hiện các trường có sẵn; người dùng chọn trường làm mã (VD: ID) và trường tên in trên tem. Mỗi giá trị của trường làm mã thành một mã QR.
  2. **Gắn form đích:** một mẫu gắn được **nhiều form**. Form là form có sẵn trong app (VD: tạo phiếu MR, ghi bảo trì) hoặc form người dùng tự tạo. Quét mã xong hiện danh sách form để chọn; chỉ hiện form người quét có quyền.
- **Bắt buộc kiểm tra trước khi làm đồng loạt.** Mọi dữ liệu trong Tool hỗ trợ phải được kiểm tra trước: nguồn mã (Kiểm tra nguồn) và từng form (đọc được nguồn, ghi được vào nơi lưu). Lưu mẫu chỉ bấm được khi tất cả đã kiểm tra đạt. Sửa nguồn hoặc form thì phải kiểm tra lại.
- **Form tự tạo** gồm 3 loại ô:
  - **Ô hiện dữ liệu:** lấy từ nguồn theo mã vừa quét, chỉ xem (VD: tên thiết bị, vị trí).
  - **Ô nhập:** chữ, số, ngày, chọn danh sách, tick, ảnh.
  - **Bảng lịch sử:** nhiều dòng của một bảng theo mã (VD: các lần sửa chữa).
- **Nơi lưu dữ liệu form tự tạo:** người tạo form chọn **loại nơi lưu: Database hoặc Google Sheet**, rồi chọn một trong hai cách:
  - lưu vào bảng (hoặc trang tính) kết quả riêng của form;
  - ghi vào bảng (hoặc trang tính) có sẵn, ghép từng ô nhập vào một cột.
- **Lưu vào Google Sheet có tần suất ghi:** Mọi lúc (ghi ngay khi gửi) / 15 phút / 1 giờ / 1 ngày.
  - Không chọn Mọi lúc thì dữ liệu gửi trong lúc chờ được **giữ tạm ở database do người tạo form chọn**. Đến giờ thì ghi sang Sheet rồi xóa bản tạm.
  - **Ghi lỗi** (mất quyền, Sheet bị xóa…): giữ nguyên bản tạm, lần sau tự thử lại. Tool hỗ trợ báo lỗi kèm mã tra cứu và nút Thử lại. Form vẫn nhận gửi bình thường.
- **Mục "Tạo mã QR code":**
  - danh sách mã QR theo mẫu, lọc có điều kiện;
  - in tem QR cho nhiều mã (mã QR + mã + tên);
  - tải ảnh QR của từng mã.
- **Quét mã QR** (trên điện thoại) mở danh sách form của mẫu, theo mã vừa quét.
- **Đăng nhập chọn theo từng form:**
  - **Form hệ thống (có sẵn):** luôn bắt buộc đăng nhập, khóa, không đổi được.
  - **Form tự tạo:** người tạo **bắt buộc phải chọn** Bắt buộc / Không cần, không có giá trị sẵn. Chưa chọn thì ô báo đỏ "Chưa chọn đăng nhập" và Lưu mẫu không bấm được.
  - **Chọn Không cần:** hiện hộp cảnh báo (ai có mã cũng xem và gửi được form, kể cả người ngoài). Phải tick "Tôi hiểu" mới bấm được Xác nhận; bấm Hủy thì ô quay về "— Chọn —".
  - **Quét khi chưa đăng nhập:** chỉ thấy form Không cần, kèm nút "Đăng nhập để thấy thêm". Đăng nhập xong vào thẳng danh sách form của mã.
- **Lưu lịch sử,** không đưa số ra trang chủ:
  - lịch sử quét: ai quét, lúc nào, mã nào, mẫu nào;
  - lịch sử tạo / sửa / xóa mẫu và form (lịch sử tạo tool):
    - **mỗi lần Lưu mẫu / Lưu form ghi 1 bản** (bản 1, bản 2…) gồm toàn bộ cài đặt lúc đó;
    - bấm vào một bản để **xem chi tiết cài đặt**, so được chỗ khác nhau giữa 2 bản;
    - **Tạo bản sao:** mở Tạo mẫu / Tạo form đã điền sẵn cài đặt của bản đó, tên thêm "(bản sao)", lưu thành mẫu / form mới; bản cũ giữ nguyên;
    - **Khôi phục:** đưa mẫu / form về đúng cài đặt của bản đó rồi sửa tiếp. Lần khôi phục cũng được ghi thành một bản mới;
    - **mẫu / form đã xóa vẫn còn trong lịch sử:** xem, Tạo bản sao hay Khôi phục đều được;
    - dùng lại xong vẫn phải theo quy tắc chung: kiểm tra lại, xem mẫu và đồng ý rồi mới lưu;
  - lịch sử in tem, tải ảnh QR.

## Đổi ID thiết bị (mục 4)

> 🔒 **CHỐT (24/12/2026, người dùng: "Chọn a hết"):**
> 1. **1a (đổi 30/12/2026):** ID mẫu = đầu mã + chữ cái đầu của nhóm + chữ cái đầu của các cột lọc khác đang chọn + 4 số, **không ghép tên thiết bị**. Người dùng: "id gì mà dài vậy. ghép cả tên thiết bị vào nữa… tec-dl-số thứ tự thiết bị trong nhóm. nếu người dùng chọn thêm 1 cột lọc nữa ví dụ lọc là văn phòng thì id mới là tec-dl-vp-0001". Mẫu 4 phần có tên (24/12) không dùng nữa. Phần đầu do người dùng chọn hoặc gõ ở ô **Đầu mã** (28/12/2026, L064); đặt sẵn theo đầu mã đang dùng nhiều nhất, chưa có thì trống.
> 2. **2a:** App nhớ ID cũ: tem QR cũ quét được, dòng Sheet còn ID cũ vẫn về đúng thiết bị. Ghi ID mới lên Sheet: từ 28/12/2026 app tự ghi, không duyệt lần nữa (người dùng chốt 2a, xem `quan-tri.md`).
> 3. **3a:** Hai ID cũ về cùng một ID mới thì chặn, báo dòng để sửa.

- **Trang** Tool hỗ trợ › Đổi ID thiết bị (`/tool/doi-ma`), chỉ trên máy tính. Gợi ý ID → sửa ngay trên bảng, hoặc xuất Excel ra sửa rồi đưa lại vào (Excel, Google Sheet; người dùng chọn cột nào là ID đang dùng, ID mới, Tên mới, tên cột đặt sao cũng được (28/12/2026); ô trống = giữ nguyên) → Xem trước → Đồng ý → đổi một lượt. Lịch sử có Trả lại như cũ.
- **Đổi ở đâu:** danh sách thiết bị, lịch sử bảo trì, lịch sử sửa chữa, ảnh, mã QR, dòng đang chờ ghi Sheet. Phiếu MAINTENANCE REQUIRED đọc danh sách thiết bị nên theo ID mới; Sheet của MAINTENANCE REQUIRED giữ nguyên ID, tên cũ (người dùng, 25/12/2026: "Main không làm"; câu trả lời ngắn, Claude hiểu "Main" là Sheet MAINTENANCE REQUIRED, còn cột tên ở Sheet Lịch sử bảo trì thì làm, `dc1031c`). Sheet Danh sách thiết bị, Lịch sử bảo trì, Lịch sử sửa chữa đổi ID theo khi Admin duyệt. Đổi tên (ở đây hoặc ở form Sửa thiết bị) thì cột tên ở Sheet Lịch sử bảo trì cũng đổi theo khi duyệt; ô trống và ô công thức giữ nguyên (điểm tự chọn).
- **Quyền:** `tool.doi_ma` soạn bảng (Biên tập trở lên, lúc đầu chỉ Admin có); bấm đổi, Làm tiếp, Trả lại chỉ Admin.
- **Điểm tự chọn (Claude), chờ người dùng duyệt:**
  1. Nhóm trống thì bỏ phần nhóm. Mỗi cột lọc lấy nhiều nhất 4 chữ cái; cột chỉ có một chữ lấy 2 chữ cái đầu. Bấm Gợi ý ID lại thì thay ID gợi ý lần trước, giữ ID gõ tay.
  2. Số thứ tự cấp theo thứ tự ID cũ; thiết bị đã đúng mẫu thì giữ nguyên, từng có ID đúng mẫu thì lấy lại ID đó.
  3. Lời nhắc "Cùng chữ … với …" (5b, 19/12) đã gỡ 30/12/2026: ID không còn ghép tên.
  4. ID cũ, ID của thiết bị đã ẩn, ID chỉ còn trong lịch sử không cấp cho thiết bị khác.
  5. Sheet còn tên cũ của thiết bị đã đổi tên bằng tool thì đồng bộ giữ tên của app.
  6. Mỗi người một bảng đang soạn, tự lưu từng ô.
  7. Máy chủ dừng giữa lúc đổi thì đồng bộ, ghi Sheet tạm ngừng tới khi Admin bấm Làm tiếp.
  8. Trả lại: thiết bị đã đổi tiếp sau lần đó giữ nguyên, app báo ra.

### Google Sheet và app có khớp không (30/12/2026)

> Yêu cầu của người dùng: "tổng tôi có là 1089 thiết bị. lấy chỉ được 995 thiết bị, không có chõ nào để sửa hay kiểm tra. làm sao người dung biết bị lõi như thé nào"; "làm sao tôi biết được 2 nguồn file và app là gống nhau???"; "nút xem trước và đổi cũng không hiện sáng. người dùng không thể thao trác".

- **Khung** ở trang Đổi ID thiết bị, thu gọn, tiêu đề có số dòng Sheet chưa vào app ở lượt đồng bộ gần nhất. Bấm **Kiểm tra dữ liệu** mới mở Google Sheet: mỗi nguồn có số dòng, số nhận được, chưa nhận được, chờ đồng bộ, khác nội dung; thiết bị chỉ có trong app; kết luận Hai bên khớp hoặc chưa khớp.
- **Sửa ID tại chỗ:** dòng trống ID, trùng ID có ô ID mới điền sẵn gợi ý. Admin bấm ghi, xem danh sách, đồng ý thì app đọc lại Sheet, ghi vào đúng ô ID (ô khác giữ nguyên, ô công thức không ghi), đọc lại để kiểm rồi đồng bộ. Lỗi khác (thiếu tên, nhóm…) thì mở dòng đó trên Sheet để sửa.
- **Dòng trùng ID** khi đồng bộ tính là lỗi (trước là cảnh báo), có lối tới khung này. Luật 3a (19/12/2026) giữ nguyên: còn trùng thì không nhận dòng nào.
- **Dòng lỗi trong bảng Đổi ID** không khóa nút nữa: đổi các dòng đúng, dòng lỗi nằm lại trong bảng.
- **Điểm tự chọn (Claude), chờ người dùng duyệt:**
  1. Nhóm trùng ID: dòng cùng tên với thiết bị mang ID đó trong app giữ ID; app chưa có thì dòng đầu giữ. Người dùng gõ lại được.
  2. Chữ có dấu ở ô ID mới ("VP cũ") coi là ghi chú khi mọi ID đang dùng đều không dấu: file thì bỏ qua và báo dòng, gõ tay thì báo lỗi.
  3. Một file có một dòng không hợp lệ thì không ghi dòng nào của file đó.

### Rõ bên cũ, bên sẽ áp dụng (30/12/2026)

> Người dùng: "Hướng dẫn chọn id cũng không rõ ràng, người dùng không biết tên nào là tên mới được áp dụng mới. Toàn phải chọn bừa".

- Chọn cột của file: mỗi cột kèm một ví dụ lấy từ file, dưới ô chọn có vài dòng "cũ → mới" đúng theo cột đang chọn.
- Bảng soạn, Xem trước, khung Tên, ID khác nhau: tiêu đề ghi "đang dùng" và "sẽ áp dụng"; bên cũ gạch ngang, bên sẽ áp dụng tô màu.
- Dòng của file bị bỏ qua: ghi số dòng và lý do ngay dưới tab, khung file giữ mở để đọc.

### Tên, ID khác nhau (25/12/2026)

> Yêu cầu của người dùng (bảng "Phần 2 database", B1, B2): "nếu đúng mà tên, id của người dùng khác thì cảnh báo và đề xuất đổi cho đồng loạt, hoặc nếu người dùng chấp nhận thì vẫn có thể nhận biết dữ liệu này."

- **Khung** ở trang Đổi ID thiết bị, thu gọn, có số dòng cần xem ở tiêu đề. So Danh sách thiết bị với nơi có giữ tên riêng: Lịch sử sửa chữa, Mã QR, Dữ liệu chung. Nơi khác lấy tên thẳng từ Danh sách.
- **Đổi theo Danh sách** (Admin): chọn dòng, đổi một lượt, có Trả lại như cũ. **Chấp nhận** (Admin): thôi báo, dữ liệu giữ nguyên, có Báo lại. **Lấy tên này**: điền vào ô Tên mới của bảng đang soạn.
- **Google Sheet (người dùng, 25/12/2026: "Nếu đã duyệt trên app thì sheet phải được đổi theo app. Nếu không thì 2 dữ liệu sẽ khác nhau"):** Lịch sử sửa chữa và Dữ liệu chung nguồn Hai chiều đổi theo app. Từ 28/12/2026 (người dùng chốt 2a) bấm đồng ý ở đây là đã duyệt: app tự ghi lên Sheet, không vào Chờ duyệt nữa; Sheet đã bị sửa khác thì hiện ở Chờ duyệt là Xung đột. Dữ liệu chung nguồn Chỉ đọc thì app không đổi, báo sửa trên Sheet. Dòng sửa chữa thêm tay không có trên Sheet nên chỉ đổi trong app.
- **Điểm tự chọn (Claude), chờ người dùng duyệt:**
  1. Chỉ khác chữ hoa, chữ thường hay khoảng trắng thì coi là giống.
  2. ID lạ chỉ xét ở Lịch sử sửa chữa, và chỉ khi đúng một thiết bị trong Danh sách mang tên đó.
  3. ID cũ đã đổi bằng tool, ID của thiết bị đã ẩn thì không coi là ID lạ.
  4. Mã QR chỉ đổi tên, giữ mã của tem đã in.
  5. Danh sách "Các lần đổi" hiện 20 lần gần nhất.

## Yêu cầu code cho phần tạo mã QR (chốt 17/12/2026)

Khi viết code tạo mã QR phải đạt đủ 3 yếu tố:
1. **Không quảng cáo.**
2. **Độ tin cậy cao.**
3. **Tốc độ phản hồi nhanh.**

Hướng làm (đã duyệt 17/12/2026, đã viết code trên nhánh `tool-qr`):
- **Tạo mã ngay trong app (server Rust)**, không gọi dịch vụ tạo QR bên ngoài. [Suy luận] Dịch vụ ngoài có thể chèn quảng cáo hoặc logo, giới hạn lượt, chậm, hay ngừng chạy; tạo trong app thì không phụ thuộc mạng ngoài.
- **Ảnh QR dạng SVG** (in tem nét ở mọi cỡ), có thêm PNG khi tải ảnh.
- **Mọi ảnh mã đều in ID và tên dưới mã** (PNG, SVG, ZIP, xem trước, ô Mã QR ở Chi tiết thiết bị), như tem. Người dùng 26/12/2026: "mã QR sao không thấy hiện ID và tên trong mã. nếu 1000 mã biết mã nào àm dán". Ảnh in đủ cả ID và tên, không cắt bớt. Mã chưa có tên thì màn xuất báo số mã thiếu tên. App tự chọn sẵn cột tên: "Tên…", rồi "Thiết bị", "Vật tư", rồi cột có chữ "tên".
- **Mức sửa lỗi** của mã đủ cao để tem bị bẩn, trầy vẫn quét được; mã chỉ chứa đường dẫn ngắn tới app kèm mã, không chứa dữ liệu thiết bị.
- **Kiểm tra trước khi in đồng loạt** theo quy tắc chung: tạo xong, app tự đọc lại từng mã để so với giá trị gốc.
- Khi viết code, người viết đưa ra thư viện và lý do để duyệt: xem điểm tự chọn 1 ở mục dưới.

## Khung đã vẽ (đã chốt 17/12/2026)

- `ToolHoTro_TaoMau`: tạo mẫu, nguồn Google Sheet.
- `ToolHoTro_TaoMau_Database`: tạo mẫu, nguồn Database.
- `ToolHoTro_TaoMau_ChuaChonDangNhap`: form tự tạo chưa chọn đăng nhập, Lưu mẫu bị khóa.
- `ToolHoTro_TaoMau_CanhBaoDangNhap`: hộp cảnh báo khi chọn Không cần đăng nhập.
- `ToolHoTro_TaoForm`: tạo form tự tạo, lưu Google Sheet (tần suất ghi, giữ tạm).
- `ToolHoTro_TaoForm_Database`: tạo form tự tạo, lưu Database (ghi ngay).
- `ToolHoTro_LichSu`: Lịch sử mã đã tạo, tab Tạo tool (các bản, xem chi tiết, so 2 bản, Tạo bản sao / Khôi phục).
- `ToolHoTro_LichSu_QuetMa`: Lịch sử mã đã tạo, tab Quét mã.
- `ToolHoTro_LichSu_InTai`: Lịch sử mã đã tạo, tab In tem / tải ảnh (kết quả đọc lại từng mã).
- `Nav`: thêm mục **TOOL HỖ TRỢ** (trước Quản trị) với 2 mục con: Tạo mã QR code, Lịch sử mã đã tạo. Các khung Tool hỗ trợ dùng mục này.
- `ToolHoTro_MauQR`: trang Tạo mã QR code: danh sách mẫu QR và form tự tạo, nút + Tạo mẫu, trạng thái ghi dữ liệu của form.
- `ToolHoTro_MauQR_LoiGhi`: form ghi Sheet bị lỗi: báo lỗi, mã tra cứu, dữ liệu giữ tạm, Thử lại.
- `ToolHoTro_MaQR`: danh sách mã của một mẫu: lọc có điều kiện, tick chọn, tải PNG / SVG từng mã, In tem / Tải ảnh nhiều mã.
- `ToolHoTro_InTem`: in tem: cài đặt tem, kiểm tra đọc lại, xem trước trang in, đồng ý mẫu rồi mới In.
  - **Xuất ra** (chọn 1): In / Tải trang tem (PDF) / Tải ảnh từng mã (ZIP: PNG + SVG).
  - **Số tem mỗi trang** do người dùng tự nhập: số cột × số hàng (bản vẽ: 3 × 5 = 15 tem). Cùng hàng với Cỡ tem, Khổ giấy.
  - Chọn Tải trang tem → nút cuối thành "Tải PDF". Chọn Tải ảnh từng mã → ẩn cỡ tem, khổ giấy, số tem mỗi trang; nút thành "Tải N ảnh".
  - Kiểm tra đọc lại và đồng ý mẫu vẫn bắt buộc với cả 3 cách xuất.


Điện thoại (quét mã, không có thanh ứng dụng dưới cùng):
- `MQuetQR_ChonForm`: quét xong, đã đăng nhập: danh sách form theo quyền.
- `MQuetQR_ChonForm_ChuaDangNhap`: chưa đăng nhập: chỉ form Không cần, nút Đăng nhập để thấy thêm.
- `MQuetQR_DangNhap`: đăng nhập, xong vào thẳng danh sách form của mã.
- `MQuetQR_Form`: điền form tự tạo (ô hiện dữ liệu, ô nhập, bảng lịch sử).
- `MQuetQR_DaGui`: đã gửi, cho biết lúc ghi vào Sheet.

## Tạo mã QR code: code đợt 1 (24/12/2026, nhánh `tool-qr`, chờ người dùng xem ảnh và duyệt)

**Đã có:** danh sách mẫu, tạo / sửa / xóa mẫu (nguồn Database hoặc Google Sheet, 2 form có sẵn), danh sách mã có lọc, in tem, tải PDF, tải ảnh, lịch sử 3 tab (so 2 bản, Tạo bản sao, Khôi phục), quét mã trên điện thoại.

Form tự tạo đợt 1, đợt 2: hai mục dưới.

**Điểm tự chọn, chờ người dùng duyệt:**
1. **Thư viện** (Rust, chạy trong app, không gọi dịch vụ ngoài): `qrcode` tạo mã; `rqrr` đọc lại (khác thư viện tạo, để lỗi bên này không che lỗi bên kia); `png`, `zip`, `flate2` tạo file; `ttf-parser` vẽ chữ Việt bằng nét từ font Be Vietnam Pro (giấy phép OFL).
2. **Mã chứa** `https://<địa chỉ app>/q/<mã mẫu 6 ký tự>?m=<mã>`. Địa chỉ lấy theo trang đang mở. **Đổi tên miền của app thì tem đã in không quét được nữa.** Mở app bằng địa chỉ nội bộ thì màn hình in có cảnh báo.
3. Mức sửa lỗi Q (theo chuẩn QR, khôi phục được khoảng 25%). Mã dài tối đa 100 ký tự.
4. **Đọc lại** ở độ nét máy in 203 dpi, đúng cỡ tem. Có một mã không đọc lại được thì khóa nút xuất. Ô nhỏ hơn 0,4 mm thì chỉ cảnh báo. Mỗi lần in / tải tối đa 1.000 mã.
5. Tem mặc định 60 × 50 mm, A4 đứng, 3 × 5. Giấy A4, A5, đứng hoặc ngang. Mã in đủ; tên tối đa 2 dòng (tem ngang 3 dòng). Có viền mờ để cắt.
6. ~~Ảnh tải từng mã chỉ có mã QR, không có chữ.~~ Đổi 26/12/2026 theo yêu cầu người dùng: ảnh nào cũng có ID và tên dưới mã.
7. ~~Một mã có nhiều tên khác nhau thì không cho lưu mẫu.~~ Đổi ở đợt 2 (24/12/2026): lấy tên ở dòng đầu, có nhắc. Dòng trùng hẳn thì gộp. Dòng không có mã thì bỏ qua và báo số dòng.
8. Danh sách mã là bản chụp lúc lưu mẫu; nguồn đổi thì bấm **Đọc lại nguồn**. App tự chọn tối đa 3 cột làm bộ lọc (cột có 2–50 giá trị khác nhau).
9. Hai quyền: `tool.qr` (xem, in, tải, lịch sử) và `tool.qr_sua` (tạo, sửa, xóa mẫu). Ban đầu chỉ Admin có. Ai có `tool.qr` đều xem được mã, tên trong mẫu và toàn bộ lịch sử.
10. Form có sẵn: **Báo sửa chữa**, **Ghi bảo trì**. Khi lưu, ít nhất một mã phải có trong Danh sách thiết bị; màn hình kiểm tra ghi "x trên y mã".
11. Một người quét lại cùng một mã trong 1 phút tính là một lần.
12. Xóa mẫu thì tem đã in báo "đã bị xóa" khi quét, tới khi khôi phục mẫu.
13. Bảng danh sách mã và lịch sử thu gọn khi mở; tự mở khi lọc hoặc tick chọn.

**Câu hỏi còn lại:**
1. App đã có tên miền dùng lâu dài chưa? Nên có trước khi in tem hàng loạt (điểm 2).

## Form tự tạo cho mã QR: code đợt 1

> 🔒 **CHỐT Form tự tạo đợt 1 và 8 điểm dưới đây (người dùng đồng ý 24/12/2026):** xem ảnh máy tính và điện thoại rồi cho merge. `migrations/0059`, `src/tool/kieu_form.rs`, `src/tool/quet.rs`, `src/server/ma_qr/form*.rs`, `src/tool/giao_dien/ma_qr/`.

- **Tạo form** (`/tool/ma-qr?form=moi&mau=…`): tên, nguồn đọc (nguồn mã của mẫu + nguồn thêm, mỗi nguồn chọn cột khớp với mã vừa quét), các ô (Hiện dữ liệu; Nhập: chữ, số có giới hạn, ngày, chọn danh sách, tick, ảnh; Bảng lịch sử), Kiểm tra, xem trước trên khung điện thoại kèm "Dòng sẽ ghi khi gửi", tick "Tôi đã xem mẫu và đồng ý" rồi mới lưu. Đổi gì cũng phải kiểm tra lại.
- **Gắn vào mẫu** (Sửa mẫu): mỗi form phải tự chọn đăng nhập. "Không cần" mở hộp cảnh báo, phải tick "Tôi hiểu…". Form mới thì chọn ngay lúc lưu form (29/12/2026), không phải sang Sửa mẫu.
- **Quét:** chưa đăng nhập chỉ thấy form "Không cần" và dòng "Còn N form cần đăng nhập"; mẫu không có form nào mở thì sang trang đăng nhập như trước. Máy chủ kiểm lại mọi ô; gửi hai lần chỉ ghi một dòng.
- **Dữ liệu đã gửi:** lọc, xem ảnh, xuất Excel / CSV, quyền `tool.qr`. Xóa form hay bỏ ô thì dữ liệu cũ vẫn còn.
- **Lịch sử mã đã tạo › Tạo form:** từng bản, so hai bản, Tạo bản sao, Khôi phục.

**Điểm tự chọn, đã duyệt 24/12/2026:**
1. Đợt 1 chỉ lưu vào bảng riêng của form trong database của app. Ghi vào bảng có sẵn, Google Sheet, tần suất: đợt 2.
2. Form thuộc về một mẫu. Tạo bản sao mẫu thì không mang form theo.
3. Khi quét, app đọc nguồn theo quyền của người lưu form lần cuối và giữ tạm tối đa 1 phút. Nguồn không đọc được thì ô báo "Chưa đọc được dữ liệu", form vẫn mở.
4. Tối đa 40 ô, 4 nguồn thêm, 3 ảnh mỗi ô, 20 dòng lịch sử, 1.000 ký tự mỗi ô chữ.
5. Gửi không đăng nhập: tối đa 30 lần trong 10 phút mỗi địa chỉ mạng, 500 lần trong 24 giờ mỗi form.
6. Lịch sử form là thẻ riêng "Tạo form" (bản vẽ gộp trong "Tạo tool").
7. Mẫu không gắn form nào vẫn lưu được, để tạo form sau (trước đây bắt buộc có form).
8. Ảnh lưu trong database của app (JPEG nén trên điện thoại, tối đa 2 MB mỗi ảnh).

## Tạo mã QR code đợt 2: nơi lưu của form, mọi bảng đều tạo được mã, tắt / bật mã (24/12/2026, nhánh `qr-form-2`)

> 🔒 **CHỐT (người dùng, 24/12/2026):**
> 1. **1b:** người dùng tự tạo trang tính và hàng tiêu đề; app chỉ thêm dòng ở cuối. App không tạo trang tính, không thêm cột, không sửa dòng cũ. Mỗi ô ghép với một cột hoặc chọn rõ "Không ghi ô này".
> 2. **2a (sửa lại, người dùng "ok"):** bảng có sẵn chọn được = bảng do Chuyển đổi dữ liệu tạo ra và Admin đã "Cho phép ghi". Danh sách thiết bị, Lịch sử bảo trì, Dữ liệu chung không chọn được. Không chọn nơi lưu thì lưu trong app.
> 3. "nhớ là a đưa bất kỳ bảng nào đều có thẻ tạo được mã", "kể cả nguồn dữ liệu bên ngoài".
> 4. "bất kỳ links nào cũng có cở chế tắt mã hoặc tuếp tục sử dụng mã".

- **Nơi lưu** (Tạo form, bước 3): Trong app / Bảng có sẵn / Google Sheet; tần suất Mọi lúc, 15 phút, 1 giờ, 1 ngày. Kiểm tra: đọc được, đủ cột, thử quyền ghi. Ghi lỗi: form vẫn nhận, dòng vẫn giữ, báo lỗi kèm mã tra cứu, tự thử lại và có nút Thử lại.
- **Nguồn mã:** bảng trong app, Google Sheet, file Excel hoặc CSV. File chưa có cột mã thì tick để app tự đánh số.
- **Tắt / bật:** từng mã (tick chọn ở Danh sách mã) hoặc cả mẫu. Quét mã đang tắt chỉ thấy "Mã QR này đang tắt.". Tem đã in giữ nguyên, bật lại là dùng tiếp. Lịch sử mã đã tạo › Tắt / bật mã ghi ai, lúc nào.

**Điểm tự chọn, đã duyệt 24/12/2026 (người dùng: "ok"):**
1. App luôn giữ một bản trong Dữ liệu đã gửi, kể cả khi đã ghi ra Sheet (thay bản chốt 17/12: giữ tạm ở database do người tạo chọn, ghi xong thì xóa).
2. Ghi lỗi thì tự thử lại sau 1, 2, 4… phút, thưa dần tới 1 giờ một lần. Bảng có sẵn thì luôn ghi ngay, không chọn tần suất.
3. Lần gửi trước khi chọn nơi lưu thì không ghi bù ra Sheet. Đổi nơi lưu thì dòng đang chờ ghi theo nơi mới; đổi về Trong app thì thôi ghi.
4. Google mất kết nối giữa chừng: lần sau app tìm dòng đó trên Sheet trước, có rồi thì không ghi thêm. Không ghép cột Thời gian gửi thì chỉ tìm trong các dòng mới thêm.
5. Cột có công thức: không cho ghép; cột công thức từng dòng thì chép công thức xuống dòng mới. Ô ảnh ghi "2 ảnh", ảnh xem trong app.
6. Cột làm mã có giá trị lặp lại với tên khác nhau: gộp thành một mã, lấy tên ở dòng đầu, có nhắc. Mã dài quá 100 ký tự: bỏ mã đó, vẫn tạo các mã khác. Không bắt buộc chọn cột tên.
7. File Excel, CSV đưa vào thành một bảng trong app (tên trùng thì thêm số), chưa cho phép ghi. Đưa file mới là bảng mới; mẫu cũ không tự đổi theo. Tối đa 10 MB, 20.000 dòng, 100 cột.
8. Mã tắt vẫn tắt khi đọc lại nguồn và khi đổi ID thiết bị. Quyền tắt / bật: `tool.qr_sua`. In mã đang tắt thì có nhắc, không chặn. Tắt cả mẫu có hỏi lại, tắt từng mã thì không.

## Dữ liệu chung

> 🔒 **CHỐT chuyển vào Tool hỗ trợ (23/12/2026):** "sẽ tạo 1 thẻ mới mang tên là Tool hỗ trợ. Thẻ này đặt trong đó. Bởi vì khi kiểm tra xong thì cần đồng bộ lại 1 lần, và không phải lúc nào cũng dùng đến"; chọn đề xuất 1a, 2a, 3a · `src/tool/`, nhánh `dlc-dot2`

- **1a:** So sánh nguồn, Lịch sử, Xử lý mã trùng, Khôi phục nằm ở Tool hỗ trợ. Khai báo nguồn, cột, khóa Google, Xem mục vẫn ở Cài đặt › Nguồn dữ liệu › Dữ liệu chung.
- **2a:** không có thẻ ở Trang chủ, chỉ ở menu trái, chỉ trên máy tính, ai được cấp quyền mới thấy.
- **3a:** so sánh, thấy sai thì sửa trên Google Sheet rồi bấm **Đồng bộ lại** ngay trong Tool. Nguồn mới của Dữ liệu chung mặc định "Chỉ khi bấm" (không tự đồng bộ).
- **Quyền** (Cài đặt › Cài đặt ứng dụng › Tool hỗ trợ): "Dữ liệu chung" (xem, xuất file; cấp được tới Người theo dõi) và "Đồng bộ lại nguồn" (cấp được tới Người quản trị). Ban đầu chỉ Admin.
- **Mã trùng, Khôi phục (24/12/2026, nhánh `dlc-hoan-thanh`):** Mã trùng là mục thứ ba trong trang (bản vẽ là cửa sổ, đặt thẳng vào trang); "Khôi phục bản này", "Trả về trước lần này" ở Lịch sử. Quyền "Sửa dữ liệu chung", ban đầu chỉ Admin. Các điểm tự chọn: `quan-tri.md`, ô Dữ liệu chung.
- **Điểm tự chọn (chờ duyệt):** nguồn đã tạo trước đó giữ nguyên lịch tự đồng bộ đang đặt; "Đồng bộ lại" xem trước số Thêm / Cập nhật / Ngừng / Không đổi / Lỗi rồi mới lưu; máy tính bảng dọc (từ 768 px) vẫn dùng được.

## Chuyển đổi dữ liệu (ĐÃ CHỐT bản vẽ 4 bước 23/12/2026, đã viết code, người dùng đồng ý merge 23/12/2026)

> Người dùng (23/12/2026): "định nghĩa tool là phải sử dụng được nhiều nguồn, có cho phép ghép vào nguồn hay không, phải đọc được nội dung của nguồn. ví dụ cột tên gì ở bảng chính, cột ở bảng phụ tên gì. đây là điều kiện đầu tiên. tên thẻ là dữ liệu chung chưa đúng. đổi thành chuyển đổi dữ liệu … đây là lên ý tưởng cho phần này"

**Người dùng đã nói rõ**
- Tên: **Chuyển đổi dữ liệu** (thay cho "Dữ liệu chung" ở menu Tool hỗ trợ).
- Điều kiện đầu tiên của tool: (1) dùng được nhiều nguồn; (2) chọn có cho ghép vào nguồn hay không; (3) đọc được nội dung nguồn, hiện tên cột của bảng chính và bảng phụ.
- 6 cặp nguồn: Excel–Excel · Excel–Database · Excel–Google Sheet · Database–Database · Database–Google Sheet · Google Sheet–Google Sheet.

**Đề xuất của người làm (chờ duyệt)**
1. Chọn nguồn: Bảng chính, Bảng phụ; mỗi bên Excel / Database / Google Sheet; bấm Kiểm tra nguồn, hiện tên cột, kiểu, vài dòng mẫu.
2. (THAY bằng "Bước 3: so sánh" bên dưới, 23/12/2026) Ghép cột: cột bảng chính ↔ cột bảng phụ, app gợi ý cột tên giống; chọn cột khóa để biết hai dòng là một.
3. Chọn cách ghép: chỉ so sánh / cho ghép vào bảng chính.
4. Xem mẫu: thêm, sửa, giống nhau, lỗi.
5. Đồng ý mẫu rồi mới chạy; lưu bản cũ; có lịch sử.

**Ràng buộc đã có:** không thêm cột ở Google Sheet; ghi Google Sheet cần quyền Người chỉnh sửa; chỉ trên máy tính; Admin cấp quyền.

**Phần đã viết ở nhánh `dlc-dot2` (So sánh nguồn, Lịch sử của Dữ liệu chung):** chưa merge, chờ quyết định.

### Bước 3: so sánh (ĐỀ XUẤT, chờ chốt)

> Người dùng (23/12/2026): "bước 3 là bước quan trọng. không thể kiểm tra sơ sài như vậy. nếu không có id thì kiểm tra như thế nào. cơ chế nào để xác định giống nhau, khác nhau, gần giống để điền. việc so sánh là để tìm ra điểm giống nhau. chứ không phải dựa sẵn trên nội dung đang có."

1. **Đưa giá trị về cùng dạng để so** (không sửa nguồn): chữ hoa/thường, dấu, khoảng trắng, dạng số, dạng ngày, bảng chữ viết tắt (ĐHKK = điều hòa).
2. **Tìm cột khớp bằng giá trị bên trong**, không dựa tên cột: tỷ lệ giá trị trùng + tỷ lệ từ trùng. Chỉ tự nhận khi hơn hẳn cột đứng nhì; không rõ thì hỏi.
3. **Không có ID: chấm điểm cả dòng.** Mỗi cột chấm 0–100% giống; cột càng nhiều giá trị khác nhau (model, tên có số) càng nặng, cột ít giá trị (tầng, tình trạng) càng nhẹ.
4. **Luật chặn, điểm cao mấy cũng không được xếp Giống:** khác số/mã (số 9 với số 40, KV54 với KV190); một bên thiếu ô ở cột phân biệt; có dòng khác điểm gần bằng (nhiều dòng y hệt nhau); hai dòng phụ cùng nhận một dòng chính.
5. **Ba nhóm:** Giống (từ 90%, không vướng luật chặn) / Gần giống (60–90% hoặc vướng luật chặn, ghi rõ lý do, chờ duyệt) / Khác (dưới 60%).

**Đo bằng bản thử (Python, dữ liệu giả có đáp án, 5 bộ mỗi loại):** bộ thường 1.650 dòng: Giống 709 đúng cả, Gần giống 541 (291 đúng là một, 250 không phải), Khác 400 đúng cả. Bộ khó (không cột ngày, thiếu model nhiều, có dòng y hệt) 1.700 dòng: Giống 248 đúng cả, Gần giống 1.116 (741 đúng dòng, 9 đúng thiết bị nhưng chỉ nhầm dòng, 366 không có thật), Khác 336 (sót 2). Khi CHƯA có luật "thiếu ô phân biệt": 34 dòng xếp Giống sai, nâng ngưỡng 90% lên 95% không giảm. Chưa thử với dữ liệu thật.

> 🔒 **CHỐT bảng chính (23/12/2026):** "không file nào chính. cái này là tự chọn. người dùng muốn cái nào chính thì nó chính thôi"

- Bảng chính do người dùng chọn mỗi lần chạy; app không đoán và không định sẵn. Đổi bảng chính thì kết quả tính lại.

**Bổ sung vào bước 3 sau khi xem một danh sách thiết bị thật (1.084 dòng; đề xuất, chờ chốt):**
- ID chỉ là một dấu hiệu: 29 ID lặp ở 90 dòng, 26 ID trong đó trỏ tới các tên khác nhau. Kiểm ID có lặp không trước khi dùng; cùng ID khác tên thì xếp Gần giống.
- 231 dòng (21%) trùng hệt nhau ở nhóm, loại, mã thiết bị, tên, vị trí, model. Các dòng y hệt thì so theo số lượng ("lệch 2 cái"), không đoán từng cái.

**Thử trên 4 Google Sheet thật (23/12/2026, bản thử Python, giấu ID rồi dùng ID chấm):**
- Hai cặp trang có ID chung (319 và 226 dòng): Giống 476, đúng cả; Gần giống 40 (34 đúng, 6 không phải); Khác 29, đúng cả. Hai cặp này nhiều khả năng cùng một nguồn nên dễ hơn thực tế.
- Phiếu kiểm kê (tiêu đề ở dòng 4, tên cột khác) so với danh mục tài sản: tự tìm đúng 3 cột; 165 Giống, 25 Gần giống, 7 Khác trên 197 dòng.
- **Luật thêm (đề xuất):** (1) tự tìm dòng tiêu đề, bỏ cột trống, cột lỗi công thức, link ảnh, email. (2) Cột số lượng không dùng để nhận dạng, chỉ báo lệch. (3) Các cột khớp được phải nhận ra riêng ít nhất 30% số dòng, không đủ thì dừng và để người dùng tự chỉ cột. (4) Ô trống cả hai bên thì bỏ qua, chỉ một bên trống mới nghi ngờ.
- **Còn yếu:** luật 4 làm bộ dữ liệu giả khó có 5 dòng Giống sai trên 328 (thiếu model ở cả hai bên). Danh sách đặt tên khác kiểu thì phải tự chỉ cột và phần lớn rơi vào Khác.

> 🔒 **CHỐT khi soi kết quả thử (23/12/2026):** hai dòng trùng hẳn tên nhưng khác mã quy cách là "2 máy khác nhau"

- Trùng tên thì ít nhất là Gần giống, chờ người duyệt; khác mã thì không bao giờ tự xếp Giống.
- Dòng chỉ có ở bảng phụ vẫn gợi ý món gần nhất: người dùng xác nhận có cặp cùng món mà app xếp Khác (tên gọi khác nhau, không có mã chung).
- Người dùng báo không sửa được file Excel kết quả: phải duyệt ngay trên màn hình.
- **Bản vẽ 4 bước đã gửi, chờ duyệt:** Chọn nguồn · Khớp cột · So sánh (nút Cùng món / Khác món / Chọn món khác) · Điền và chạy (chọn cách điền từng cột, tick dòng thêm mới, xem mẫu, đồng ý). Dòng chưa duyệt thì không điền.

> 🔒 **CHỐT bản vẽ 4 bước, cách điền, ghi Database (23/12/2026):** "ok. 3 a" · đang viết code, nhánh `dlc-dot2`

- Bốn bước như bản vẽ. Cách điền chọn cho từng cột; dòng chỉ có ở bảng phụ thì tick từng dòng muốn thêm.
- Database (3a): chỉ ghi được vào bảng Admin cho phép; bảng tài khoản không đọc, không ghi.

> 🔒 **CHỐT thêm (23/12/2026):** "bảng dữ liệu trên database tự sinh ra cho đúng với cột đúng không. thêm nữa vì đây là tool hỗ trợ nên phải thêm ghi chú rõ ràng để người dùng biết mà thực hiện. thêm 1 việc nữa. nếu người dùng muốn điều chỉnh nội dung cho phù hợp thì các bản phụ có điều chỉnh theo hay không. người dùng có quyền chọn có hoặc không"

- **Bảng tự sinh:** đưa một nguồn vào Database thì app tạo bảng có đúng các cột của nguồn đó.
- **Ghi chú:** mỗi bước có ghi chú việc cần làm (ngoại lệ của quy tắc "không chữ giải thích", chỉ cho tool này).
- **Sửa nội dung:** người dùng sửa được giá trị; công tắc **"Điều chỉnh bảng phụ theo": Có / Không**.

**Điểm tự chọn (chờ duyệt):** bảng tự sinh lưu tách khỏi bảng của app, không đụng cấu trúc bảng đang có; công tắc bảng phụ chọn riêng từng bảng, mặc định Không; bảng phụ chỉ sửa ô ở cột đã khớp, không thêm cột, không thêm hay xóa dòng; bảng phụ là file Excel thì xuất file mới, không sửa được file trên máy người dùng.

> 🔒 **CHỐT Lịch sử (23/12/2026):** "Thiếu lịch sử. Để người dùng biết đã làm gì" · đã có code

- Mỗi lần bấm chạy là một dòng: lúc, người làm, việc, bảng, số dòng thêm, số ô sửa ở bảng chính và bảng phụ, kết quả. Mở ra thấy từng ô trước / sau và do đâu (sửa tay, lấy từ bảng phụ, sửa theo bảng chính), các dòng đã duyệt Cùng món / Khác món, cách đã chọn.
- **Điểm tự chọn (chờ duyệt):** nút "Trả lại như cũ" cho từng lần, ô đã có người sửa sau đó thì giữ nguyên và báo ra; lịch sử không xóa được; "Tải file của lần này".

> 🔒 **CHỐT trả lại như cũ, quyền xem lịch sử (23/12/2026):** "ok, có nút trả lại như cũ, admin xem hết lịch sử" · `src/server/chuyen_doi/chay.rs`, `lich_su.rs`, nhánh `dlc-dot2`

- Nút "Trả lại như cũ" ở từng lần chạy. Ô đã có người sửa sau đó thì giữ nguyên và báo ra. Admin thấy mọi lần, người khác chỉ thấy lần của mình.

> **Người dùng yêu cầu thêm (23/12/2026), đã có code, người dùng xem ảnh và đồng ý merge:**

- "phải có key json, vậy có hướng dẫn người dùng lấy key và add key như thế nào chưa" · "Add cả tài khoản cần để truy cập": ô thêm Google Sheet hiện email của khóa kèm nút chép, quyền cần cấp, 7 bước lấy khóa và thêm vào app · `huong_dan.rs`
- "Cần thêm mô tả cho tool này": khung "Tool này để làm gì" ở bước 1.
- "Đừng ghi bản chính hay phụ nữa mà ghi rõ là bảng cần điền kết quả và bảng dữ liệu": đổi trên mọi màn hình, thông báo, lịch sử. Các đoạn cũ trong file này còn chữ "bảng chính", "bảng phụ" là hai bảng đó.
- "ghi là ghi nội dung chọn hay toàn bộ nội dung, ví dụ bảng 1 có số lượng, bảng 2 có ngày bảo trì": chỉ ghi các cột đã ghép. Cột chỉ có ở bảng dữ liệu: ghi ra bảng mới hoặc file mới thì tích "Lấy thêm cột"; ghi vào Google Sheet thì không thêm cột.
- "Nếu bảng chính là excel thì sao": file gốc giữ nguyên, kết quả là file Excel mới, tích lấy thêm cột được.

**Điểm tự chọn (chờ duyệt):**
- Giới hạn: 6 nguồn, mỗi nguồn 20.000 dòng, 100 cột, 400.000 ô; file Excel 10 MB; 2.000 ô sửa tay một lần.
- Bảng của app (Danh sách thiết bị, Lịch sử bảo trì, Lịch sử sửa chữa năm nay, Dữ liệu chung) chỉ đọc, ai có quyền xem bảng đó mới chọn được.
- Bảng tự sinh do Admin tạo thì ghi được ngay; người khác tạo thì chờ Admin bật "Cho phép ghi".
- Hai quyền ở Quản trị: dùng tool (đọc, so sánh, xuất file) và ghi vào bảng; ban đầu chỉ Admin có. Người có quyền dùng tool đọc được mọi Sheet đã chia sẻ cho email của khóa "Dữ liệu chung".
- Ô có công thức không ghi đè. Số chưa rõ như "1.234" không ghi, báo để sửa tay. Dòng mới thêm sau dòng cuối có nội dung, cột công thức thì chép công thức dòng trên.
- Trước khi ghi đọc lại nơi ghi, ghi xong đọc lại để kiểm. Mỗi lúc chỉ một lần ghi.
- File kết quả chỉ có nội dung, không giữ màu, công thức, gộp ô, các tab khác. Tải lại file được trong 90 ngày; nhật ký từng ô giữ mãi.
- Chạy xong thì bản nháp mới trống; mẫu khớp cột đã lưu dùng lại được. Lần "Tạo bảng mới" không có nút trả lại cho bảng mới tạo.
- Trang Dữ liệu chung cũ (So sánh nguồn, Lịch sử) không còn trên menu, vẫn mở được bằng đường dẫn.

**Đã có code (23/12/2026):** phần lõi so sánh `src/server/chuyen_doi/{chu,cot,dong}.rs`, 18 bài kiểm. Chạy trên dữ liệu thật: 476 dòng Giống đúng cả, Khác đúng cả, Gần giống 34 đúng và 7 không có thật (luật trùng tên đưa thêm 1 dòng vào chờ duyệt). 12.000 dòng so 12.000 dòng dưới 1 giây (máy thử, bản tối ưu). Phần còn lại (đọc nguồn, bản nháp, ghi, lịch sử, giao diện) đã có code và merge cùng ngày.


## Chuyển đổi dữ liệu: bảng tổng số lượng và bảng chi tiết (28/12/2026)

> Người dùng: "một bên là bảng chi tiết, một bên là bảng số lưởng tổng. thêm phần chọ loại này để khi so sánh kết qua đúng. ví vụ tài sản ghi 11, thì bên danh sách ghi được 11 món, 11id khác nhau. đây cũng là yếu tố để thay đổi id làm sao mà vãn có thể hiểu được".

- **Bước 2 Khớp cột:** mỗi bảng chọn **Chi tiết từng món** (mặc định) hoặc **Tổng số lượng**, kèm cột số lượng. Hai bảng cùng loại thì so một dòng với một dòng như trước.
- **Bước 3 So sánh:** một dòng tổng nhận nhiều món. Khung **Đối chiếu số lượng**: Đủ, Thiếu, Dư, Chưa ghi số lượng; từng dòng có số ghi, số món có, các món (cột riêng nhất của bảng chi tiết, thường là ID). Món gần giống chưa duyệt không tính, ghi "chờ duyệt".
- **Bước 4 Điền** (điểm tự chọn):
  - Bảng cần điền là bảng chi tiết: mọi món nhận ô của dòng tổng (VD Mã tài sản). Dòng tổng không thêm thành món.
  - Bảng cần điền là bảng tổng: chỉ lấy ô mà mọi món đều ghi như nhau; 11 món 11 ID khác nhau thì không lấy ID nào.
  - Cột số lượng không so với từng món, trừ khi chọn "Lấy bảng dữ liệu" cho cột đó.
- Đổi loại bảng thì các dòng đã duyệt phải duyệt lại.
- **Đổi ID xong vẫn so được:** ô ghi ID cũ được hiểu là ID đang dùng (bảng `ma_thiet_bi`), không ghi ID cũ đè lên ID mới. ID cũ chỉ gồm chữ số thì bỏ qua vì dễ nhầm với số lượng, STT.

## Quét mã QR trong app (28/12/2026)

Người dùng: "app thiếu mục quét mã qr, để vào thằng form trên mã". `src/tool/giao_dien/quet_ma.rs`, `src/tool/doc_qr.rs`, đường dẫn `/quet-ma`.

- **Chỗ mở:** điện thoại: nút **Quét mã** ở đầu mọi trang; máy tính: **Quét mã QR** ở cuối menu trái. Mọi tài khoản đều có; form nào mở được thì theo quyền như khi quét bằng camera của máy.
- **Quét được tem của app:** mã có một form thì vào thẳng form; nhiều form thì hiện danh sách để chọn. Tem in ở địa chỉ cũ của app vẫn dùng được.
- **Sửa chữa theo người quét** (người dùng 29/12/2026: "khi mở mã QR phải dẫn đến from này nếu là thiết bị có trong danh sách thiết bị … nếu bộ phận khác mới mở from yêu cầu sửa chữa"): mẫu gắn form Báo sửa chữa thì **kỹ thuật** vào **Sửa chữa thiết bị** (`/maintenance/repairs?them=<ID>`, đã chọn thiết bị), **bộ phận khác** vào **Báo sửa chữa**. Kỹ thuật = Admin, hoặc người thuộc Bộ phận kỹ thuật chọn ở Cài đặt; chưa chọn thì lấy bộ phận duy nhất có tên "kỹ thuật", không có nữa thì Người quản trị (`nguoi_ho_tro::la_ky_thuat`).
  - Điểm tự chọn: kỹ thuật chưa có quyền "Sửa chữa thiết bị" thì mở Báo sửa chữa; mẫu gắn thêm form khác (ví dụ Ghi bảo trì) thì vẫn hiện danh sách để chọn; quét bằng camera của máy cũng vào thẳng form khi chỉ có một form có sẵn.
- **Mã không phải của app, mã đang tắt, mẫu chưa có form:** báo lý do ngay dưới khung, camera vẫn mở để quét mã khác.
- **Không mở được camera** (bị chặn, trình duyệt trong Zalo, app chạy bằng `http`): nút **Chụp hoặc chọn ảnh có mã**.
- Ảnh đọc trên máy người dùng, không gửi đi. Rời trang là tắt camera.

**Form tạo xong là dùng được (L068):** lưu form mới là gắn vào mẫu luôn. Người tạo phải chọn "Bắt buộc" hay "Không cần" đăng nhập rồi mới lưu được, đúng mục chốt 17/12 và 24/12.

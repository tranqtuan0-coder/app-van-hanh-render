# VIỆC CÒN LẠI (một chỗ duy nhất)

> Người dùng yêu cầu 26/12/2026: "gom về 1 docs". Mọi việc chưa làm, chờ chốt, chờ thử, chờ duyệt ghi ở **file này**; file khác chỉ trỏ về đây.
> Xong việc nào thì xóa dòng đó ở đây và ghi vào `tien-do.md` mục 5. Phát sinh việc mới thì thêm vào đây.
> Đối chiếu với code ngày 26/12/2026, bản `e57f2a2`.

## Sổ yêu cầu của người dùng

> Người dùng yêu cầu 27/12/2026: "Tất cả các ý kiến, mục tôi yêu cầu đều phải được ghi nhận từng bước để chuẩn bị kỹ."
> Nhận yêu cầu là ghi ngay một dòng: nguyên văn, chia bước, trạng thái từng bước (✓ xong và đã kiểm, ▶ đang làm, ○ chưa làm). Xong cả dòng thì chuyển sang `tien-do.md` mục 5.

| Ngày | Yêu cầu (nguyên văn) | Các bước |
|---|---|---|
| 30/12 | "Gửi vào nhóm được không"; "Đồng ý. Riêng mục 4 thì cần chỉ định người gọi dc" | ✓ Tra: Zalo cho bot vào nhóm, trưởng nhóm xác nhận · ✓ Chốt: thêm nhóm ở mục G, chọn nhóm làm nơi nhận báo cáo, form ghi "Cả nhóm sẽ thấy nội dung này", nhóm nhận đúng phần đã tick; trong nhóm bot chỉ trả lời người admin chỉ định · ✓ Người dùng 30/12: "Tôi muốn tôi là người xác nhận", "Ok" = bỏ bước nhắn riêng, ai gõ @bot trong nhóm thì hiện chờ admin gốc cho phép · ✓ Viết code, test, thử trên trình duyệt với Zalo giả · ○ Người dùng thử với nhóm Zalo thật |
| 29/12 | "Bot có định kỳ gửi nội dung báo cáo được không, có cài đặt nội dung báo cáo ở sever không. Ví dụ báo cáo năng lượng" (câu hỏi, chưa phải lệnh viết code) | ✓ Xem code: bot mới chỉ trả lời khi có người hỏi, chưa có gửi định kỳ · ✓ Người dùng chốt 29/12: "1a, miễn phí" = tin chữ, Render gói miễn phí; đồng ý đề xuất: "Báo cáo tự gửi" ở mục G, admin chọn nội dung, lịch ngày / tuần / tháng và giờ, người nhận (theo quyền từng người), Xem trước, Gửi thử · ✓ Viết code, test, thử trên trình duyệt với Zalo giả · ○ Người dùng thử với Zalo thật |
| 29/12 | Ảnh form "Sửa chữa thiết bị": "khi mở mã QR phải dẫn đến from này nếu là thiết bị có trong danh sách thiết bị. do thiết bị có sẵn (bộ phận kỹ thuật). nếu bộ phận khác mới mở from yêu cầu sửa chữa" | ✓ Form có sẵn "Báo sửa chữa" của mẫu QR đổi theo người quét: kỹ thuật vào Sửa chữa thiết bị (chọn sẵn thiết bị), bộ phận khác vào Báo sửa chữa · ✓ Quét bằng camera của máy, mẫu có một form có sẵn thì vào thẳng form · ✓ Test, thử giao diện điện thoại 3 tài khoản (`giao-dien/tool-ho-tro.md`, Quét mã QR trong app) |
| 29/12 | Ảnh iPhone, Nhật ký hoạt động: "Đổi kiểu nhập. Kiểu này đâu nhập ngày thaán được" | ✓ Ô ngày dùng chung cho mọi form: trên điện thoại chạm vào ô là mở lịch của máy, không hiện bàn phím số; máy tính vẫn gõ hoặc bấm lịch |
| 29/12 | "Tôi có 1 con bot zalo, làm sao add vào app để trả lời nội dung của tôi" (câu hỏi, chưa phải lệnh viết code) | ✓ Tra cách nối, xem code: app chưa có phần nào về Zalo · ✓ Người dùng 29/12: "Chọn đề xuất" = chỉ người có tài khoản trong app (nhắn mã liên kết một lần, xem đúng quyền), trả lời theo mẫu câu, số lấy từ database, không dùng AI. Loại bot: "Bot của a là bot miễn phí" = Zalo Bot, có Bot Token · ✓ 29/12: "Mỗi lần hỏi phải liên kết lại à", "Tôi muốn add vào trên giao diện sever luôn" → bỏ mã liên kết ở Tài khoản của tôi: admin gốc gắn bot và thêm người ngay trong app, mỗi người một lần · ✓ Viết code, merge `ffdec9a` (`giao-dien/quan-tri.md`, mục G); chưa thử với Zalo thật |
| 29/12 | "Tôi đang nghi ngờ phiên làm việc này đã bỏ đi bước đọc lại yêu cầu đã chốt. Tất cả các yêu cầu tôi chốt đều bị tự ý thay đổi" | ✓ Dừng merge, đọc lại các mục chốt trong docs · ✓ Tìm ra 4 chỗ làm khác (dưới) · ✓ Đối chiếu, lập bảng đúng / sai: `doi-chieu-chot.md` (7 mục sai) · ✓ Sửa 7 mục về đúng chốt, test, thử trình duyệt, đo tốc độ, đo RAM · ✓ Merge |
| 29/12 | "Nguồn database có nhiều nguồn. Chọn đúng nguồn cho từng loại" | ✓ Soát quét mã, form, Đổi ID, Tool hỗ trợ, Báo cáo: đã đọc đúng database của từng nhóm dữ liệu · ✓ Bảng giữ Google Sheet của mã QR, báo cáo đặt vào nhóm Bảng dùng chung, có test khi nhóm nằm ở database khác · ✓ Merge |
| 29/12 | "Đã có database. Sao lại hỏi google sheet. Thống nhất mỗi dữ liệu đều có database riêng. Google sheet là chi mở khi đồng bộ thôi." | ✓ Form quét mã, nguồn ngoài của Báo cáo đọc bản trong database, tự đồng bộ ngầm, Admin xem và bấm ở Cài đặt dữ liệu › Dữ liệu chung · ✓ Thử trình duyệt, tắt hẳn Google form vẫn đủ dữ liệu · ✓ Hồ sơ, Hướng dẫn vận hành, ô Hồ sơ ở Trang chủ đọc database (lần soát trước bỏ sót) · ✓ Test, merge |
| 29/12 | "Phần quét mã đi đến form rất chậm. Kiểm tra chậm là do đâu" | ✓ Đo với database ở xa: máy chủ hỏi database 6 lượt nối tiếp; đọc mã xong lại tải cả trang và hỏi lại từ đầu; form chờ đọc hết bảng nguồn mới hiện (`read.md` L072) · ✓ Hỏi cùng lúc, ghi lịch sử quét sau, chuyển trang tại chỗ, form hiện trước rồi điền dữ liệu nguồn · ✓ Test, đo lại, merge |
| 29/12 | "Vật tư có 2 mục, 1 là danh sách, 2 là kiểm kê. Kiểu như bảo trì" | ✓ Cài đặt dữ liệu › Vật tư: nhóm Danh sách vật tư, nhóm Kiểm kê, mỗi nhóm có "+ Thêm nguồn" · ✓ Bỏ nhóm thứ ba tự thêm; nguồn nhập, xuất đang có nằm ở Kiểm kê · ✓ Test, thử trình duyệt, merge |
| 29/12 | "rồi giao diện không có chổ chọn tất cả giao diện, chổ tắt từng loại giao diện" | ✓ Khung Giao diện theo mùa có hàng ô chọn luôn hiện: "Tất cả" và từng loại, bấm là lưu ngay · ✓ Test, thử trình duyệt, merge |
| 29/12 | "bàn tay gì ghê vậy. đổi mẫu khác. giống bàn tay của con trỏ" | ✓ Bàn tay trắng viền đen (Phosphor Icons, giấy phép MIT) gắn trong app, dùng cho mọi chỗ kéo · ✓ Chụp ảnh, merge |
| 29/12 | "vụ tải lại trang với tự đông chuyển lên đầu ở phần cài đặt có sửa luôn chưa" | ✓ Thử từng mục trong Cài đặt: chọn ứng dụng ở phần quyền nhảy lên đầu; Lưu, đổi logo tải lại cả trang; ▲▼ đóng khung Đổi tên · ✓ Sửa cả ba · ✓ Test, thử trình duyệt, merge |
| 29/12 | "rồi tự xóa chỗ thêm dữ liệu hay sao???" (ảnh: Năng Lượng › Nước thủy cục, "Chưa có số liệu", không có nút thêm) | ✓ Nguyên nhân: nút vẫn có trong code; app không thấy nguồn Google Sheet nào của Nước thủy cục nên giấu nút, không nói lý do · ✓ Chưa nhập được thì hiện lý do ở chỗ nút, Admin bấm vào là tới Cài đặt dữ liệu · ✓ Test, thử trình duyệt, merge · ○ Vì sao nguồn không còn trên máy người dùng: chưa xác minh, chờ người dùng xem Cài đặt dữ liệu › Năng Lượng |
| 29/12 | "chổ nào kéo thả có thay con trỏ mặc định thành hình bàn tay bốc chưa. cho tôi cái ảnh xem tôi diễn tả đúng không" | ✓ Soát: bảng Năng Lượng kéo ngang đã có; danh sách slide và khung chỉnh slide ở Báo cáo thì chưa · ✓ Hai chỗ đó: rê vào là bàn tay mở, giữ chuột là bàn tay nắm · ✓ Thử trình duyệt, chụp ảnh, merge |
| 29/12 | "chổ ảnh này nói hoài mà chưa sửa. người dùng đẻ chuọt vào phải hiện lên. nút hình quá nhỏ, kể car danh sách có hình cũng to bằng kích cở dòng hiện tại" (ảnh: dòng phiếu sửa chữa ghi "📷 1") | ✓ Nguyên nhân: thẻ phiếu chỉ ghi chữ "📷 1", không có ảnh; Danh sách thiết bị chỉ có nút 📷 nhỏ · ✓ Mọi danh sách có ảnh: ảnh cao bằng dòng, rê chuột vào dòng hiện ảnh lớn, bấm thì phóng to · ✓ Test, thử trình duyệt, đo tốc độ, đo RAM, merge |
| 28/12 | "thứ 2. app thiếu mục quét mã qr, để vào thằng form trên mã" | ✓ Nút Quét mã ở đầu trang (điện thoại), cuối menu (máy tính): mở camera, thấy tem là vào form; nhiều form thì chọn · ✓ Không mở được camera thì chụp hoặc chọn ảnh có mã · ✓ Test, thử trình duyệt, merge · ○ Người dùng xác nhận trên file thật |
| 28/12 | "Tôi là admin mà còn không có quyền dùng form của mình thì các tài khoản khác làm sao dùng???" (ảnh: quét DC00001 báo chưa có quyền dùng form nào) | ✓ Nguyên nhân: mẫu không có form nào đang gắn, trang báo nhầm là thiếu quyền · ✓ Lưu form mới là gắn vào mẫu luôn; form cũ chưa gắn lần nào thì migration 0089 gắn · ✓ Câu báo nói đúng lý do · ✓ Test, thử trình duyệt, merge · ○ Người dùng xác nhận trên file thật |
| 28/12 | "một bên là bảng chi tiết, một bên là bảng số lưởng tổng. thêm phần chọ loại này để khi so sánh kết qua đúng. ví vụ tài sản ghi 11, thì bên danh sách ghi được 11 món, 11id khác nhau. đây cũng là yếu tố để thay đổi id làm sao mà vãn có thể hiểu được" | ✓ Chuyển đổi dữ liệu: chọn bảng tổng số lượng / bảng chi tiết từng món, cột số lượng; một dòng tổng nhận nhiều món, báo đủ, thiếu, dư · ✓ Đổi ID xong vẫn biết các món thuộc dòng tài sản nào (bảng còn ghi ID cũ thì app hiểu là ID đang dùng) · ○ Người dùng xác nhận trên file thật |
| 28/12 | "mối lần chọn cùng món thì lại load lại trang, mỗi lần load lại trang lại ẩn đi. gây khó chịu." (Chuyển đổi dữ liệu › So sánh) | ✓ Nguyên nhân: mỗi lần bấm dựng lại cả bước · ✓ Bấm chỉ đổi nút ở dòng đó, giữ chỗ cuộn, giữ Ẩn / Hiện; bước 4 cũng vậy · ✓ Thử trình duyệt, merge · ○ Người dùng xác nhận trên file thật |
| 28/12 | "ĐỔI ID CŨNG KHÔNG DÙNG ĐƯỢC" (ảnh: tab DANH SÁCH THIẾT BỊ bị khóa, đòi cột "ID cũ", "ID mới") | ✓ Nguyên nhân: tool chỉ nhận tab có đúng các tên cột đó · ✓ Tab nào có dữ liệu cũng tick được, tự chọn cột ID đang dùng, ID mới, Tên mới · ✓ Cùng lỗi ở Vật tư › Đưa dữ liệu từ Google Sheet, Excel: tự chọn cột · ✓ Thử trình duyệt, đo RAM, merge · ○ Người dùng xác nhận trên file thật |
| 28/12 | "ảnh minh họa luôn luôn không được cố định tên từng cột" (kèm ảnh file danh mục: STT, Tên, Loại, Phiên bản, Ngày cập nhật, Hiệu lực, file) | ✓ Tìm: nhiều đầu cột, nhãn ô nhập còn ghi tên của app · ✓ Đầu cột, nhãn ô nhập, file tải về ghi theo tên cột trong file: Bảo trì, Vật tư, Hồ sơ, Hướng dẫn · ✓ Thử bằng file có đúng các cột trong ảnh · ○ Người dùng xác nhận trên file thật |
| 28/12 | Phần cuối của "không ép cứng": Sheet yêu cầu sửa chữa (MAINTENANCE REQUIRED) | ✓ Chọn tab, hàng tiêu đề, cột ở Cài đặt dữ liệu; chỉ 4 cột bắt buộc · ✓ Test, thử trình duyệt, đo RAM, merge · ○ Người dùng xác nhận trên file thật |
| 28/12 | "bộ lọc tôi muốn lọc đúng tên trong file"; "ví dụ file tôi ghi là bộ phận. thì bộ lọc cũng phải ghi là bộ phận" | ✓ Hướng dẫn vận hành: nút lọc là chữ ghi trong file, bỏ nút "Khác" · ✓ Nhãn bộ lọc và đầu cột theo tên cột trong file: Danh sách thiết bị, Kế hoạch, Lịch sử, Đổi ID, Vật tư, Hồ sơ, Hướng dẫn · ✓ Test, thử trình duyệt, đo RAM, merge · ○ Người dùng xác nhận trên file thật |
| 28/12 | "phần này cũng vậy. ép cứng, trong cài đặt cũng không có chỗ để thêm nguồn" (trang Hướng dẫn vận hành) | ✓ Tìm: tên tab, tên 7 cột, tên thư mục viết cứng · ✓ Cài đặt dữ liệu › Hồ sơ kỹ thuật: chọn file, tab, hàng tiêu đề, cột cho Danh mục hồ sơ và Hướng dẫn vận hành · ✓ Test, thử trình duyệt, đo RAM, merge · ○ Người dùng xác nhận trên file thật |
| 28/12 | "thêm phần nữa. trong code có tính toán, nhưng file không có. có thể đề xuất 2 hướng. 1 tạo thêm cột trên app để tính toán, 2 bỏ qua phần tính toán này. áp dụng cho toàn app" | ✓ Tìm: chỉ 4 file Năng Lượng bắt buộc có cột tính toán · ✓ Mỗi cột thiếu chọn "Tính trên app" hoặc "Bỏ qua" · ✓ Test, thử trình duyệt, đo RAM, merge · ○ Người dùng xác nhận trên file thật |
| 28/12 | "thêm 1 vấn đề là không phân biệt in hoa, in thường, xóa khoảng trằng thừa trong code, cột id luôn ép cứng 1 kiểu nên không thể nào nhận diện file được" | ✓ Tìm: ID chỉ nhận 2 đến 32 ký tự không dấu, khác khoảng trắng là hai ID · ✓ Nhận mọi kiểu ID, so không phân biệt hoa thường, khoảng trắng, ký tự ẩn (Bảo trì, Sửa chữa, Vật tư, Form QR) · ✓ Test, thử trình duyệt, merge · ○ Người dùng xác nhận trên file thật |
| 28/12 | "Lưu ý kiến này vào file để ai khác biết mà viết đúng ngay từ đầu" (về không ép cứng nội dung file) | ✓ Quy tắc cứng ở `CLAUDE.md`, cách làm ở `quy-trinh-repo.md` mục 5.3 |
| 28/12 | "ĐÂY LÀ LỖI LỚN. NẾU NGƯỜI DÙNG ĐỔI TÊN THÌ FILE KHÔNG HỢP LỆ"; "TÔI NHẮC LẠI. VIỆC THÊM NGUỒN LÀ CÓ KIỂM TRA VÀ CHỌN CỘT HIỂN THỊ NỘI DUNG. KHÔNG ÉP CỨNG BẤT KỲ 1 FILE NỘI DUNG NÀO Ở TRONG CODE" | ✓ Tìm: mọi nguồn trừ Dữ liệu chung so đúng nguyên tên cột, Banquet đọc cứng cột C đến G · ✓ Bảng Ghép cột ở Thêm nguồn và Sửa nguồn (Thiết bị, Lịch sử bảo trì, Sửa chữa, Năng Lượng, Vật tư, thẻ tự tạo, Banquet) · ✓ Test, thử trình duyệt, đo RAM, merge · ✓ Sheet yêu cầu sửa chữa (`sua_chua/sheet_map.rs`) và Hồ sơ (`ho_so/logic.rs`, `huong_dan/logic.rs`): chọn cột như các nguồn khác · ○ Người dùng xác nhận trên file thật |
| 28/12 | "tôi vừa phát hiện code ép cứng việc chọn đầu mã id" | ✓ Tìm: 4 dòng tấm sân khấu / catwalk và Gợi ý ID đều viết cứng "KT" · ✓ Admin chọn bộ phận ở CHECKS-CC-DC, ô Đầu mã ở Đổi ID thiết bị · ✓ Test, thử trình duyệt, đo RAM, merge · ○ Người dùng xác nhận trên file thật |
| 28/12 | "tôi cũng vừa phát hiện code ép cứng phần lọc và phần danh sách các cột nhóm và loại" | ✓ Tìm: ô lọc lấy từ dữ liệu; form Thêm thiết bị khóa nhóm, loại · ✓ Gõ được nhóm, loại mới trong form · ✓ Test, thử trình duyệt, đo RAM, merge · ○ Người dùng xác nhận trên file thật |
| 28/12 | "Tiếp đến bây giờ là phần ảnh. Ảnh lưu vào google sheet dạng gì. Tôi muốn nó dạng ảnh chèn trong ô" | ✓ Tra cách làm, trả lời · ✓ Người dùng: "Bậy. Phần chèn ảnh đã có code. Sao không dùng lại", "không tạo file sheet mới" → dùng lại tool Chèn ảnh vào ô, ghi thẳng vào chính Sheet · ✓ Viết code hai cột ảnh của Sheet MAINTENANCE REQUIRED (nút bật ở Cài đặt dữ liệu, mặc định tắt; cách chạy: `docs/giao-dien/tool-chep-anh.md` mục "App tự đặt ảnh phiếu sửa chữa") · ✓ Thử với Google giả · ✓ Đo RAM, merge · ○ Người dùng thử trên Google Sheet thật |
| 28/12 | "Đẩy qua code app vận hành" | ✓ Đã đẩy `main` (`2fb986f`) sang `app-van-hanh-render` |
| 28/12 | "cài superpowers cho tài khoản này"; "nhớ dùng superpower cho toàn bộ tài khoản này" | ✓ Plugin đã có trong phiên làm việc · ✓ Ghi quy tắc vào `CLAUDE.md` |
| 27/12 | "tôi muốn có 1 báo cáo bằng powerpoint. báo cáo tháng, quý, năm. các hạng mục tôi chọn trong app, hoặc có thể thêm nguồn bên ngoài, có thể tự chọn nội dung hiển thị. có phân tích nếu là dữ liệu bảng. có thể thêm slide… tải về được" (`giao-dien/bao-cao.md`) | ✓ Thiết kế, duyệt · ✓ Phần 1: thẻ, nguồn trong app, gợi ý, kiểu, màu, đổi kỳ, tải · ✓ Phần 2a: nguồn ngoài, ghép nguồn, so sánh chéo · ✓ Phần 2b: ảnh bìa, ảnh trước / sau, kế hoạch kỳ tiếp · ✓ Phần 3: tinh chỉnh từng slide |
| 27/12 | "có lưu các bản tạo sẵn, sau này cần làm chỉ cần thay đổi kỳ lọc là ra kết quả mới không" | ✓ Đổi kỳ ra báo cáo mới, bản cũ giữ nguyên · ✓ Kiểm trên app thử |
| 27/12 | "tìm thêm mẫu đi" · "Ok. Thêm 12 mẫu" | ✓ Tìm mẫu · ✓ Viết kiểu 15 đến 26 · ✓ Slide Nhiều biểu đồ · ✓ Test đầy đủ, đo RAM, merge |
| 27/12 | "App đang lag, việc tải dữ liệu trên máy local đang chậm" | ✓ Đo từng trang, tìm nguyên nhân · ✓ Sửa · ✓ Đo lại (L062) · ○ Người dùng xác nhận trên máy |
| 27/12 | "Tại sao lại để lỗi này xảy ra" (về việc app chậm) | ✓ Ghi nguyên nhân ở L062 · ✓ Thêm bước đo tốc độ bắt buộc trước khi merge (`quy-trinh-repo.md` mục 5.1) |
| 27/12 | "Tất cả các ý kiến, mục tôi yêu cầu đều phải được ghi nhận từng bước để chuẩn bị kỹ" | ✓ Sổ này · ✓ Quy tắc trong `CLAUDE.md` |
| 27/12 | "kiểm tra lại tính toán của thẻ tổng quan. hôm nay 5, 7 ngày tới 7, sao đếm ra 5" | ✓ Tìm nguyên nhân: ô "Tháng" của thẻ Lịch tiệc ở Trang chủ chỉ đếm từ hôm nay tới cuối tháng · ✓ Sửa thành trọn tháng, khớp trang Tổng quan Lịch tiệc · ✓ Test, kiểm trên app thử |
| 27/12 | "Tôi đang thấy bất cập về báo cáo. 1. Không thêm ảnh, không đổi mẫu ảnh bìa slide được. Không có add slide mẫu" | ✓ Chọn ảnh bìa · ✓ Ảnh trước, sau từ phiếu sửa chữa · ✓ Đổi mẫu bìa ngay ở slide bìa · ✓ Chèn ảnh vào slide · ✓ Nút "+ Slide mẫu": xem mẫu, bấm là thêm |
| 27/12 | "2. Vì là báo cáo nên phải có thêm kế hoạch, không có chỗ để chọn kế hoạch cho kỳ tiếp" | ✓ Slide Kế hoạch kỳ tiếp: chọn việc từ các thẻ, tự gõ thêm · ✓ Có sẵn trong gợi ý báo cáo · ✓ Đổi kỳ thì kế hoạch theo kỳ mới |
| 28/12 | "phần dưới trang đang trùng nội dung tháng 12 2 lần" | ✓ Chân slide: tên báo cáo đã có kỳ thì không ghi kỳ lần nữa (app và file `.pptx`) · ✓ Test, xem lại trên app thử |
| 28/12 | "ok/đồng ý" (chốt 6 mục nhóm B, đều phương án a) | ✓ 1. Ba cột xác nhận MAINTENANCE REQUIRED: chỉ ghi khi có người thao tác thật · ✓ 2. Việc đã duyệt trong app không duyệt lần hai ở Chờ duyệt ghi Sheet · ✓ 3. Nhiều file cùng loại: Admin chọn một file nhận dòng mới · ✓ 4. ID thiết bị bị sửa trên Sheet: báo Admin xác nhận "có thể là thiết bị cũ đổi ID" · ✓ 5. Giữ nhãn "Chờ nhà thầu" · ✓ 6. Thiết bị, lần bảo trì thêm tay từ trước: liệt kê cho Admin chọn dòng ghi bù |

| Nhóm | Số việc |
|---|---|
| A. Làm được ngay, không cần người dùng | 2 |
| B. Cần người dùng chốt hoặc gửi thông tin | 3 |
| C. Đã có code, chờ thử với dữ liệu, máy thật | 6 |
| D. Điểm tự chọn đang chạy trong app, chờ duyệt | 12 nhóm |

## A. Làm được ngay

1. **Rà các trang dựng nội dung trong `Suspend` / `Transition` có `StoredValue`, signal tạo bên trong:** bấm nút đúng lúc đang tải lại có thể treo cả trang như ở Chuyển đổi dữ liệu (`read.md`, L067). Trang khác có bị hay không: chưa kiểm. Các chỗ `Suspend` đọc từ hai `Resource` (L071): `nguon_du_lieu/hang_nut.rs`, `nguon_du_lieu/mod.rs`, `cai_dat/ung_dung_khoa.rs`, `event_visual/giao_dien/ccdc/mod.rs`, `chuyen_doi/nguon.rs`, `chuyen_doi/lich_su.rs`, `ma_qr/lich_su.rs`, `nang_luong/giao_dien/so_lieu.rs`, `bao_tri/thiet_bi/mod.rs`, `lich_su_sua_chua/mod.rs`, `chi_tiet/mod.rs`, `lich_su/mod.rs`.
2. **Cài đặt dữ liệu mở chậm khi database ở xa:** `sua_chua/server/service.rs::settings_view` hỏi database 5 lượt nối tiếp, mỗi lượt chờ một vòng đường mạng (đo 28/12/2026: khoảng 1 giây khi trễ 200 ms). Gộp lại hoặc hỏi cùng lúc. Có từ trước, không do bản `3a327d1`.

(Thẻ tự tạo và Vật tư có ô ở Cài đặt dữ liệu, chọn được database: đã viết 27/12/2026, `giao-dien/quan-tri.md` › Cài đặt mới.)

## B. Cần người dùng chốt hoặc gửi thông tin

1. **Chỉ số điện tòa nhà:** tên các cột thật trên Sheet. Trang đang ghi "Chờ bổ sung" (`nang-luong.md`, G5).
2. **Màn ảnh nào còn chưa ưng** (Google Drive: đã làm, xem `quan-tri.md` mục F).
3. **Tên miền dùng lâu dài** của app, nên có trước khi in tem QR hàng loạt: đổi tên miền thì tem đã in không quét được.

## C. Đã có code, chờ thử thật

1. **Render:** bản có mã `3a327d1` đẩy 28/12/2026 (người dùng: "xong tự đẩy code qua app vận hành"); đã build hay chưa [Chưa xác minh]. Lần trước hết phút build (L045).
2. **Google Sheet thật:** khóa Google phải là Người chỉnh sửa ở Danh sách thiết bị, Lịch sử bảo trì, Lịch sử sửa chữa, 4 file Năng Lượng, các file Dữ liệu chung Hai chiều. Thử ghi, sửa, duyệt trong một ngày.
3. **Kết nối Google Drive với tài khoản Google thật; link thư mục Drive thật; ảnh AppSheet thật; Chèn ảnh vào file trên Drive thật** (`tool-chep-anh.md`).
4. **Điện thoại thật:** quét tem QR, chụp ảnh, xuất file trên iPhone.
5. **Hộp thư BEO thật:** tự quét mail, từ khóa BEO theo nhóm.
6. **Lỗi đã sửa, chờ người dùng xác nhận:** trạng thái từng lỗi ở `read.md`, Nhật ký lỗi. Còn tìm nguyên nhân: L023 (Google 403, kiểm chia sẻ Sheet), L024 (ExclusiveLock, xem `DATABASE_URL` có `-pooler` không). Chờ thử trên máy cá nhân: L006, L046.

## D. Điểm tự chọn chờ duyệt

App đang chạy theo các điểm này. Đã chốt 3 điểm ngày 26/12/2026: xuất CHECKS-CC-DC có ghi nhật ký; Hồ sơ, Hướng dẫn xem được là tải được; Năng Lượng không có nút xóa ngày. Người dùng duyệt gộp hoặc nói điểm nào cần đổi.

| Phần | Chi tiết ở | Các điểm |
|---|---|---|
| Đổi ID thiết bị; Tên, ID khác nhau | `tool-ho-tro.md` | 8 + 5 |
| Tạo mã QR đợt 1 | `tool-ho-tro.md` | 11 (2 điểm khác đã đổi theo yêu cầu) |
| Chuyển đổi dữ liệu | `tool-ho-tro.md` | giới hạn, quyền ghi, lịch sử, bảng tự sinh |
| Chèn ảnh nhiều file, nhiều sheet | `tool-chep-anh.md` | 4 |
| Dữ liệu chung | `quan-tri.md`, `tool-ho-tro.md` | 10 + 8 + 10, lịch tự đồng bộ |
| Ghi ngược Sheet; tách quyền; Xem thử; Thông báo | `quan-tri.md` | 7 + 7, Xem thử, 4 |
| Năng Lượng | `nang-luong.md` | 10 + 9 + 6, cách tính trung bình |
| Báo cáo | `bao-cao.md` | 26 |
| Bảo trì | `bao-tri.md` | ảnh thiết bị, sửa trong danh sách, Người thực hiện |
| Sửa chữa | `sua-chua.md` mục 4 | điểm 22/12, cách nhận dòng, Xuất file, tách quyền |
| Hồ sơ, Hướng dẫn vận hành | `ho-so.md` | 9 + 14 |
| Lịch tiệc, CHECKS-CC-DC, Tổng quan, khung ảnh | `lich-tiec.md`, `task-ccdc-cai-dat.md`, `tong-quan.md`, `read.md` 9n | Lịch tuần 3, CHECKS-CC-DC 13 + bản điện thoại + nhóm thiết bị, Tổng quan 6 + 5 + biểu đồ + thứ tự thẻ, khung ảnh 12 |

## Không làm

- Form QR ghi vào nhiều tab: mỗi form chỉ cần một nơi lưu [Suy luận]; làm khi người dùng yêu cầu.
- Đẩy sang repo deploy: chỉ khi người dùng yêu cầu từng lần.

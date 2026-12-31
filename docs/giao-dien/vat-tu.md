# Vật tư — yêu cầu, phần đã chốt, điểm tự chọn

Người dùng 26/12/2026: "Làm 1 thẻ có tên là vật tư đi". Đã gửi 6 bản vẽ và 4 câu hỏi kèm đề xuất, người dùng trả lời "Ok" → hiểu là duyệt bản vẽ và các đề xuất **1b, 2a, 3a, 4a**.

## Đã chốt

- **1b.** Một thẻ chứa cả vật tư tiêu hao và thiết bị, dụng cụ; có ô lọc để tách.
- **2a.** Đưa dữ liệu từ Google Sheet vào một lần, sau đó làm trong app, lưu ở database. Sheet cũ giữ nguyên, app không ghi lên. **Thêm 27/12/2026** (người dùng: "thẻ vật tư cũng không có chỗ chọn nguồn"): Vật tư có ô riêng ở Cài đặt dữ liệu, thêm nhiều nguồn, tự đồng bộ theo chu kỳ (`quan-tri.md` › Cài đặt mới). Cách đưa vào một lần vẫn dùng được.
- **3a.** Số còn = lần kiểm kê gần nhất **của từng kho** + nhập − xuất sau đó, cộng các kho lại. Chưa kiểm kê lần nào thì ghi "Chưa kiểm", không ghi 0.
- **4a.** Người quản trị và Admin nhập, xuất, kiểm kê; mở cho vai trò khác ở Cài đặt.
- Màn hình: thẻ Trang chủ (Đã hết, Sắp hết, Lượt xuất), Tổng quan, Danh sách vật tư, Chi tiết, Nhập xuất, Kiểm kê. Màu `#8a5a1f`.
- Theo quy tắc chung: xóa là xóa thật, hộp hỏi ghi rõ mất bao nhiêu lượt, ảnh; bảng dài thu gọn khi mở trang; bảng nào cũng tạo được mã QR (nguồn "Vật tư › Danh sách vật tư" ở Tạo mẫu QR và Chuyển đổi dữ liệu).

## Ba cách tính tồn (người dùng yêu cầu 26/12/2026, thay phần tính của 3a)

Nguyên văn: "Có các cách đếm tồn kho như sau. Người dùng tự chọn: 1. Số liệu kiểm kê là số thực, số liệu không kiểm được thì lấy bằng kỳ kế tiếp gần nhất. 2. Số liệu tồn kho tháng trước trừ cho số lượng xuất + nhập tháng này. Số liệu kiểm kê dùng để chốt nên chọn số nào. 3. Số liệu ban đầu là số chuẩn, người dùng kiểm kê sai số liệu thì phải đi tìm lại cho đủ. 4. 1 vật tư có thể xuất hiện ở nhiều kho. 5. Người dùng có thể áp dụng linh hoạt các cách tính dựa trên loại vật tư (có đề xuất)".

| Mã | Tên trong app | Khi kiểm kê lệch |
|---|---|---|
| `KIEM` | Theo kiểm kê | Lấy số đếm. Tháng không đếm thì hiện số của kỳ có đếm gần nhất |
| `SO` | Theo sổ (tồn tháng trước + nhập − xuất) | App hỏi: Chốt số đếm hay Chốt số sổ |
| `CHUAN` | Theo số ban đầu | Giữ số sổ, báo "Lệch −1" cho tới khi đếm lại khớp |

Chọn theo loại, theo nhóm, hoặc riêng từng vật tư (riêng > nhóm > loại). Điểm tự chọn, người dùng đồng ý 26/12/2026:

- Mặc định: Vật tư theo kiểm kê; Thiết bị, dụng cụ theo số ban đầu.
- Đề xuất theo quy tắc viết sẵn: dụng cụ → theo số ban đầu; vật tư có lượt nhập, xuất trong 90 ngày → theo sổ; không có → theo kiểm kê.
- Đổi cách tính chỉ áp dụng từ lần kiểm kê sau, số đang có không đổi. Người quản trị trở lên được đổi.
- "Kỳ kế tiếp gần nhất": lấy kỳ có đếm ngay sau; chưa có thì lấy kỳ trước gần nhất cộng nhập, trừ xuất.
- Lần đếm đầu tiên ở một kho là số ban đầu của kho đó.

## Điểm tự chọn (người dùng đồng ý 26/12/2026)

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
11. Đưa từ Google Sheet: chỉ Admin, xem trước rồi mới ghi, làm lại không ghi trùng. Mã đã có trong app thì giữ nguyên. Dòng thiếu mã, số, kho, ngày thì không đưa vào và ghi rõ tab, số dòng. Mã có hai tên: Admin tick mã nào là cùng một món. Mã không tick, hoặc cùng ngày cùng kho ghi hai số khác nhau ở lượt mới nhất, thì cả mã để Chưa kiểm (không cộng thiếu).
12. Bong bóng thông báo đếm lượt nhập, xuất, kiểm kê mới của người khác.

## Lấy nhiều tab một lượt (người dùng hỏi và đồng ý 26/12/2026)

"Nếu 1 file có nhiều sheet cần lấy thì làm như thế nào. Có gom về 1 database để tính toán được không???, gộp như như thế nào". Dán link một lần → app đọc 15 dòng đầu mỗi tab, tự nhận là Danh mục, Kiểm kê, Nhập, Xuất hay Nhập, xuất → tick các tab → xem trước chung → đưa vào trong một giao dịch, gộp theo mã vật tư. Điểm tự chọn, người dùng đồng ý 26/12/2026:

- Bảng nhập, xuất cần cột mã, ngày, kho, số lượng. Nhận nhập hay xuất theo cột "SL nhập", "SL xuất", cột việc, hoặc chữ Nhập, Xuất trong tên tab, tên cột ngày. Không rõ thì không cho tick và ghi lý do.
- Dòng nhập, xuất chỉ có mã thì lấy tên ở danh mục; mã không có ở đâu thì không đưa vào.
- Cùng ngày vừa nhập, xuất vừa kiểm kê: số đếm là số cuối ngày.
- Hai dòng nhập, xuất giống hệt nhau tính là hai lượt; hai dòng kiểm kê giống hệt nhau tính một.
- Loại của vật tư mới chọn riêng từng tab, có gợi ý theo tên tab, tên cột.

### Không đọc được file, không chọn được tab (người dùng 30/12/2026)

"Rồi thẻ vật tư cũng không đọc được file gửi. Không chọn được tab bên trong. Không hiện lý do để người dùng biết"; "Đầu tiên cái nút X này không có".

- Một tab không lấy được thì chỉ khóa tab đó, các tab khác vẫn chọn được. Tab khóa ghi chữ đỏ "Không chọn được: …" kèm lý do; đầu file ghi "4 tab, 1 tab không chọn được".
- File Excel nằm trên Drive dán bằng link Google Sheet: app tải về đọc như file Excel.
- Tab chỉ có biểu đồ hoặc ảnh: khóa riêng tab đó.
- Mức tối đa của một tab tính theo số ô, dòng tăng khi cột giảm (người dùng 30/12/2026, CHỐT 31/12/2026): dòng × cột ≤ 1.000.000, tối đa 100 cột. 5 cột 200.000 dòng, 10 cột 100.000, 25 cột 40.000, 100 cột 10.000. Vượt thì khóa riêng tab đó, câu báo ghi số thật: "Tab này có 100.000 dòng, 20 cột. Với 20 cột, app lấy được tối đa 50.000 dòng." File tải lên tối đa 10 MB.
- Tab chỉ có hàng tiêu đề mà tick chung với tab khác: vào danh sách bỏ qua kèm lý do, các tab còn lại vẫn đưa vào được.
- Nút × nổi rõ, đứng yên cùng thanh tên khi cuộn: áp dụng cho mọi cửa sổ (`src/components/ui/dialog.rs`, `src/components/modal.rs`).
- Khung chọn file và tab (`src/components/nhieu_bang.rs`, `src/server/nhieu_bang.rs`) dùng chung với Báo cáo, thẻ tự tạo, Tool hỗ trợ nên các chỗ đó cũng đọc được như trên. Riêng cửa sổ thêm nguồn tự đồng bộ vẫn không nhận file Excel trên Drive, như trước.

## Nguồn chia hai mục (người dùng 29/12/2026)

"Vật tư có 2 mục, 1 là danh sách, 2 là kiểm kê. Kiểu như bảo trì". Cài đặt dữ liệu › Vật tư có nhóm Danh sách vật tư và nhóm Kiểm kê, mỗi nhóm một "+ Thêm nguồn". Nguồn vào nhóm nào theo cột đã chọn (`api/sheet_sources.rs::muc_vat_tu`), không theo tên file.

- Thêm ở Kiểm kê: bắt buộc chọn Mã, Tên, Số đếm, Ngày, Kho.
- Điểm tự chọn, chờ duyệt: nguồn nhập, xuất kho đang có thì hiện ở mục Kiểm kê. Không có mục thứ ba.

## Trong code

`src/vat_tu/` (`api.rs`, `logic.rs`, `server/`, `giao_dien/`), `src/home/card_vat_tu.rs`, nhóm database `vat_tu` (`migrations_nhom/vat_tu/`), quyền `vattu.*` ở `src/apps.rs`. Số còn không lưu thành cột mà tính từ các lượt (`SO_CON` ở `server/doc.rs`). Đồng bộ theo nguồn: `server/dong_bo.rs`. Ranh giới gói: `tests/vat_tu_isolation.rs`.

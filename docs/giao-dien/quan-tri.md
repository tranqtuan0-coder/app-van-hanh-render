# Giao diện Cài đặt (trước 24/12/2026 tên là Quản trị)

> 🔒 **CHỐT (24/12/2026):** "đổI TÊN THẺ quẢN TRỊ THÀNH CÀI đặt". Menu và mọi câu chỉ đường trong app ghi **CÀI ĐẶT**. Vai trò "Người quản trị" giữ nguyên. Chữ "Quản trị" còn lại dưới đây chỉ mục này.

Tài liệu này ghi lại giao diện các màn hình Quản trị đã chốt trên bản vẽ (canvas).
**Giao diện đã chốt từng màn hình.** Đối chiếu code ngày 19/12/2026 (chi tiết: `docs/bao-cao-so-sanh-code.md`): đã có code theo bản mẫu cho Người dùng, Bộ phận, Nhật ký thay đổi, Nguồn dữ liệu, Cài đặt ứng dụng (ngoại lệ, xem thử), Tài khoản của tôi, tab Cài đặt mục A, B, E (TASK-139, 144, 150, 176, 177, 178, 214, 215→218); mục C. Database và mục D. Cài đặt database cho dữ liệu (đợt 2: hiện nhóm, đổi tên) đang viết trên nhánh `quan-tri-database`, chưa vào main; luồng Chuyển dữ liệu của mục D (đợt 3–4) có code trên nhánh `chuyen-du-lieu`, chờ duyệt. Chưa có code: Dữ liệu chung (TASK-199), Ghi lên sheet / Chờ duyệt ghi Sheet, ô Năng Lượng. Khi viết code cho phần nào phải hỏi kỹ phần đó, và mỗi phần code phải được duyệt trước.

- Bản vẽ gốc nằm ở `docs/giao-dien/ban-mau/` (các file `.dc.html`, cần trình xem canvas mới hiển thị đúng).
- Quy tắc chung giống `bao-tri.md` mục 1: bỏ chữ giải thích, nút và ô lọc cùng hàng tiêu đề (không đủ chỗ thì xuống hàng ngay dưới), ngày dd/mm/yyyy, chữ in hoa trong code đổi thành chữ thường.
- Code hiện tại: `src/pages/settings.rs`, `src/components/settings_*.rs`, menu ở `src/components/nav.rs` (`SETTINGS_TABS`).
- Tên người, bộ phận và nội dung trong bản vẽ là dữ liệu giả.

## 1. Chung

- **Quy tắc ghi ngược vào Google Sheet (E4, J7 — quy tắc đầu tiên, áp cho mọi dữ liệu app ghi ngược vào Sheet):**
  - App **chỉ tự ghi đối tượng mới** (thêm dòng cuối Sheet), không ghi đè toàn bộ.
  - **Sửa hoặc xóa** đối tượng đã có (kể cả xóa lần bảo trì) thì **Admin phải duyệt từng dòng** (ô tích từng dòng) ở màn hình Chờ duyệt ghi Sheet (`NguonDuLieu_DLC_ChoDuyet`) rồi mới ghi lên Sheet. Ngoại lệ 28/12/2026: việc Admin đã đồng ý ở Tool hỗ trợ thì ghi luôn.
  - Trong lúc chờ duyệt, người dùng app vẫn thấy nội dung đã sửa. Đến lượt đồng bộ từ Sheet lên app thì app vẫn lấy nội dung của Sheet; chỉ khi Admin duyệt ghi lên Sheet thì nội dung mới mới hiện lâu dài.
> 🔒 **CHỐT code ghi ngược lên Sheet + màn hình Chờ duyệt (Bảo trì, 23/12/2026):** thêm thiết bị / lần bảo trì tự ghi một dòng cuối Sheet; sửa thiết bị, xóa lần bảo trì chờ Admin duyệt từng dòng; chỉ ghi ô có đổi; đọc lại trước khi ghi (Sheet đã đổi thì xung đột: Giữ bản app / Giữ bản Sheet) và sau khi ghi; lỗi thì chờ ghi, lượt đồng bộ sau ghi lại; ẩn thiết bị không ghi; **không thêm cột nào vào Sheet**; Sheet có hai dòng trùng ID thì không nhận cả hai (3a) · `src/server/ghi_sheet/`, `src/api/ghi_sheet.rs`, `src/components/settings/nguon_du_lieu/cho_duyet.rs`, migration `0040`

> 🔒 **CHỐT 28/12/2026 (người dùng: "ok/đồng ý", đều phương án a), migration `0083`:**
>
> 1. **Ba cột của Bộ phận kỹ thuật ở Sheet MAINTENANCE REQUIRED:** app chỉ ghi khi có người thao tác trong app; chữ gõ trên Sheet giữ nguyên (`sua-chua.md`).
> 2. **Việc Admin đã đồng ý ở Tool hỗ trợ** (Đổi ID thiết bị, Tên/ID ghi khác nhau, Trả lại như cũ) không chờ duyệt lần nữa, app tự ghi lên Sheet. Ô trên Sheet đã bị sửa khác thì vẫn thành xung đột để Admin chọn. Sửa ở form Sửa thiết bị, sửa và xóa lần bảo trì vẫn chờ duyệt.
> 3. **Nhiều file cùng loại đang bật** (Danh sách thiết bị, Lịch sử bảo trì, từng loại Năng Lượng): nút **Nhận dòng mới** ở từng file, mỗi loại một file. Chưa chọn thì dòng mới chờ và ô nguồn báo. Sửa thiết bị thì app tìm ID ở từng file và ghi vào file có dòng đó.
> 4. **ID bị sửa thẳng trên Sheet:** app không thêm ID đó thành thiết bị mới ngay, mà hiện ở khung "ID đổi trên Google Sheet" (màn hình Chờ duyệt): **Đổi ID thiết bị này** hoặc **Thiết bị mới**. App nghi khi: file mất một ID từng thấy, và có ID lạ cùng tên, cùng nhóm. Đổi cả ID lẫn tên trên Sheet thì app không nhận ra, vẫn coi là thiết bị mới.
> 5. **Dòng thêm tay từ trước:** khung "Chưa có trên Google Sheet" (màn hình Chờ duyệt, thu gọn, bấm Hiện mới đọc Sheet): chọn dòng, bấm Ghi lên Sheet.
>
> Điểm tự chọn (Claude): lần đồng bộ đầu của một nguồn mới thì không nghi đổi ID · khung "Chưa có trên Google Sheet" gồm cả thiết bị từng có trên Sheet nay không còn, có nhãn "Từng có trên Sheet"; lần bảo trì lấy từ Sheet mà đã bị xóa trên Sheet thì không liệt kê · mỗi lượt ghi bù tối đa 200 dòng.

**Điểm tự chọn (chờ duyệt, 23/12/2026):**

1. Nút "Ghi lại" ở màn hình Chờ duyệt để thử ghi ngay các dòng mới đang chờ.
2. Ô đang có công thức trên Sheet thì không ghi đè, báo lý do; cột công thức của dòng mới thì chép công thức dòng trên.
3. Xóa lần bảo trì mà người thực hiện / hỗ trợ / ghi chú trên Sheet đã khác thì báo xung đột. Nhiều dòng giống hệt nhau: xóa đúng dòng theo thứ tự.
4. Sửa nhiều lần trước khi duyệt: mỗi trường một dòng, giá trị cũ là của Sheet; sửa về như cũ thì dòng chờ tự mất.
5. Bỏ thay đổi (hoặc Giữ bản Sheet): app quay về nội dung của Sheet; lần bảo trì đã xóa thì hiện lại.
6. Dòng mới chèn ngay dưới dòng dữ liệu cuối, không ghi đè ghi chú nằm phía dưới.
7. Điện thoại: cột Nguồn và Người sửa nằm dưới nội dung thay đổi.

- **Chỉ Admin thấy đủ Quản trị.** Tài khoản thường (không phải Admin) chỉ thấy mục "Tài khoản của tôi" trong Quản trị; không thấy màn hình nào khác. Khung `TaiKhoan_NguoiThuong`, `MTaiKhoan_NguoiThuong` (menu dùng tùy chọn `chiTaiKhoan` của `Nav`).
- **Không hiện ở trang Tổng quan / trang chủ.** Mọi thẻ của Quản trị chỉ xuất hiện trong mục Quản trị.
- **Menu Quản trị:** Tài khoản của tôi · Người dùng · Bộ phận · Nhật ký thay đổi · Nguồn dữ liệu · Cài đặt ứng dụng (code đang gọi là "Ứng dụng").
  - **Đã bỏ "Nhật ký tải dữ liệu"** (code đang có tab `exports`). **Chỉ ẩn tab, vẫn ghi nhật ký tải** (`export_logs`): luật "tài khoản đã có hoạt động thì chỉ Khóa, không Xóa" đếm cả nhật ký này (`src/server/auth/admin.rs`, hàm `activity_count`).
  - **Đã bỏ "Nhật ký đăng nhập"** (code đang có tab `logins`). **Chỉ ẩn tab, vẫn ghi nhật ký đăng nhập**: việc khóa đăng nhập tạm khi sai mật khẩu đọc nhật ký này (`src/server/auth/throttle.rs`, bảng `login_attempts`).
  - Trong code, "Tài khoản của tôi" hiện cho mọi vai trò (`src/pages/settings.rs`). Đã chốt: tài khoản thường mở mục này trong Quản trị, menu Quản trị của họ chỉ có mục này. Bấm tên mình ở cuối menu trái cũng mở trang này (QT3 trong bản đánh giá: giữ cả hai đường).
- Nút lọc kiểu "chữ + số" (số nằm sau chữ) thay cho các dòng tóm tắt.

## 2. Màn hình máy tính

### Người dùng (`/settings?tab=users`)

- **Hàng tiêu đề:** "Người dùng" · ô tìm theo tên · ô chọn Vai trò · ô chọn Bộ phận · nút "+ Thêm tài khoản".
- **Nút lọc:** Hoạt động · Đã khóa · Chờ đổi mật khẩu · Chưa từng đăng nhập · Tổng tài khoản.
- **Bảng:** Họ tên (nhãn "Bạn" ở hàng của chính mình) · Tên đăng nhập · Vai trò · Bộ phận (★ = trưởng bộ phận, "Chưa phân") · Trạng thái (Hoạt động / Đã khóa, "Khóa đăng nhập N phút") · Đăng nhập gần nhất ("Chưa đăng nhập", "Chờ đổi mật khẩu").
- **Thao tác mỗi hàng:** nút "Sửa" và nút "⋯" mở danh sách: Mở khóa đăng nhập (khi đang bị khóa tạm) · Đặt lại mật khẩu · Khóa tài khoản · Xóa tài khoản. Hàng của chính mình chỉ có "Sửa".
- **Khác code:** dòng tóm tắt đổi thành nút lọc; ô tìm, ô Vai trò, ô Bộ phận là phần mới ([Suy luận] code chưa có); 4 nút riêng gom vào "⋯".

### Bộ phận (`/settings?tab=departments`)

- **Hàng tiêu đề:** "Bộ phận" · ô tìm · nút "+ Thêm bộ phận".
- **Nút lọc:** Đang dùng · Ngừng · Tất cả. Cùng hàng có nút "N người chưa phân bộ phận ›" (mở trang Người dùng).
- **Bảng:** Bộ phận (chấm màu; bộ phận ngừng: tên xám + nhãn "Ngừng dùng") · Mã · Trưởng bộ phận (★ tên, hoặc nhãn "Chưa có trưởng") · Thành viên.
- **Thao tác mỗi hàng:** Sửa · Ngừng / Bật lại · Xóa (chỉ khi không còn thành viên).
- **Khác code:** bỏ chữ "(ngừng dùng)" ghép vào tên, "⚠ Chưa có trưởng" thành nhãn, dải thông báo người chưa phân bộ phận rút thành một nút.

### Nhật ký thay đổi (`/settings?tab=audit`)

- **Hàng tiêu đề:** "Nhật ký thay đổi" · ô tìm trong nội dung · nút "Xóa bộ lọc".
- **Hàng lọc:** Người thực hiện (có "Hệ thống / dòng lệnh") · Đối tượng · Hành động · từ ngày – đến ngày (dd/mm/yyyy).
  - **Ô Đối tượng (E3):** Thiết bị · Tài khoản · Bộ phận · Ứng dụng · Nguồn Google Sheet · Dữ liệu chung · Lịch sử bảo trì · Sửa chữa · Lịch tiệc · Hồ sơ · Năng Lượng. Đã bỏ "Kế hoạch năm" và "Nhập dữ liệu".
- **Bảng:** Thời gian · Người thực hiện · Đối tượng · Hành động (nhãn màu Thêm / Sửa / Ẩn / xóa / Nhập) · Nội dung, có "Xem chi tiết" mở ô Trước / Sau.
- **Phân trang:** "1–20 / 356" · ‹ Trước · Trang 1 / 18 · Sau ›.
- **Khác code:** bỏ nút "Tìm" (tìm khi bấm Enter), bỏ nhãn trên từng ô lọc, rút gọn dòng "Hiển thị … bản ghi".

### Nguồn dữ liệu (`/settings?tab=sources`)

Chia theo 5 ứng dụng chính, đúng tên trong menu: **Bảo trì · MAINTENANCE REQUIRED · Lịch tiệc · Hồ sơ · Năng Lượng** (dòng nút số 4, mỗi nút có chấm màu: đỏ = có nguồn lỗi, vàng = cảnh báo, xanh = ổn). Bỏ ô email tài khoản dịch vụ ở hàng tiêu đề. Đã chốt cả 5 ô. Sau nút "Dữ liệu chung" có thêm tab **Cài đặt** (xem dưới).

- **Email chia sẻ ở từng nguồn (chốt 17/12/2026):** mỗi nguồn Google Sheet / Drive có dòng "Chia sẻ cho (tên khóa) ⧉" và email của khóa mà ứng dụng đang dùng (mục B của tab Cài đặt). Đổi khóa thì email ở dòng nguồn đổi theo. Hướng dẫn cài đặt bước 2 không còn ghi email cố định, chỉ nói "thêm email ghi ở dòng nguồn". Bản mẫu: Bảo trì, MAINTENANCE REQUIRED, Lịch tiệc (Banquet), Dữ liệu chung dùng Khóa chính (`app-reader@…`); Hồ sơ, Năng Lượng dùng Khóa Hồ sơ (`ho-so-reader@…`).

- **Tính năng chung: đồng bộ nguồn vào database (đã chốt).** Mọi nguồn ngoài (Google Sheet…) được đồng bộ vào database; **ứng dụng chỉ đọc trên database**, không đọc thẳng Google Sheet khi người dùng thao tác. Áp dụng cho mọi danh sách dùng làm "Nguồn dữ liệu" của Hạng mục (xem `sua-chua.md`). Hiện code đã làm cách này cho Danh sách thiết bị (`src/server/sheet_sync/db.rs`, hàm `sync_equipment` → bảng `equipment`). Danh sách nguồn mới **không cần tạo bảng mới**: dùng **bảng dùng chung** ở ô Dữ liệu chung (xem dưới).
  - **Nhắc lại 29/12/2026:** "Thống nhất mỗi dữ liệu đều có database riêng. Google sheet là chỉ mở khi đồng bộ thôi." Link Google Sheet dán ở Tạo mã QR, form, Báo cáo cũng theo quy tắc này: `server/ban_sao.rs`, bảng `ban_sao_sheet` (nhóm Bảng dùng chung). Sheet chỉ mở khi thêm hoặc kiểm tra nguồn, bấm Đọc lại nguồn / Đồng bộ app, và khi bộ lập lịch tới hạn. Danh sách ở cuối ô Dữ liệu chung.
  - Điểm tự chọn, chờ duyệt: tự đồng bộ 15 phút một lần (đổi được từng bảng); bảng không còn mẫu, form, báo cáo nào dùng thì bỏ sau một ngày.

#### Ô Bảo trì (đã chốt)

3 khung: `NguonDuLieu_BaoTri` (bình thường), `NguonDuLieu_BaoTri_MoRong` (đã mở chi tiết lỗi và hướng dẫn), `NguonDuLieu_BaoTri_LoiHeThong` (lỗi hệ thống; dòng nguồn báo khóa lỗi).

- **3 nhóm, đúng tên trang con:** Danh sách thiết bị · Lịch sử bảo trì · Lịch sử sửa chữa. Mỗi nhóm có số nguồn sau tên, nút "Hướng dẫn cài đặt ▾" và "+ Thêm nguồn" (bấm ở nhóm nào thì form biết sẵn loại dữ liệu). Một nhóm có thể có nhiều nguồn.
- **Mỗi nguồn:** tên · ID · vùng đọc · hàng tiêu đề · nhãn khớp cột ("✔ Đủ 8/8 cột" / "✖ Thiếu cột …") · Trạng thái · Tự đồng bộ (+ "Lần tới") · Lần gần nhất (Đồng bộ, Kiểm tra, **Ghi lên sheet**) · Kiểm tra kết nối · Đồng bộ · "⋯" (Sửa / Tắt nguồn / Xóa nguồn).
  - **Đổi tên nút (21/12/2026, `task-ccdc-cai-dat.md` mục 5b, đã viết code):** nút "Đồng bộ" cũ đổi thành **"Đồng bộ app"** (Sheet → app). Thêm nút **"Kiểm tra dữ liệu"** đặt sau "Kiểm tra kết nối", trước "Đồng bộ app" ở cột nút của mỗi hàng; kết quả ("Sheet có N dòng mới, N dòng khác app…") hiện ở cột trạng thái. "Đồng bộ app" mờ cho tới khi bấm Kiểm tra dữ liệu và Sheet có dữ liệu mới/khác. Nguồn Sheet ở đây chỉ một chiều nên không có nút "Đồng bộ sheet". Hộp xem trước cũng đổi tên "Đồng bộ app: …", nút xác nhận chỉ sáng khi có thay đổi. Ô Tự đồng bộ: "Tắt (chỉ khi bấm Đồng bộ app)".
- **Chi tiết lỗi (số 8), ẩn sẵn, bấm nhãn mới mở:**
  - Lỗi cả nguồn (ví dụ thiếu cột): lần xảy ra · nguyên nhân · ảnh hưởng · tiêu đề đang đọc được (cột sai tô đỏ) · các bước sửa · Mở sheet / Kiểm tra lại.
  - Lỗi từng dòng: bảng Mức (Lỗi / Cảnh báo) · Dòng · Ô · **Nội dung đọc được** · Lỗi · **Cách sửa** · "Mở ô ↗".
  - Thiết bị có trong ứng dụng nhưng không còn trong sheet (QT5, đã chốt): đồng bộ **tự ẩn** và ghi nhật ký thay đổi; khung báo "N thiết bị đã tự ẩn vì không còn trong sheet" liệt kê từng thiết bị, mỗi dòng có nút **Hiện lại**. Thiết bị đã bấm Hiện lại thì giữ hiện: các lượt đồng bộ sau không tự ẩn lại và không đưa vào khung báo nữa.
- **Hướng dẫn cài đặt (số 12), ẩn sẵn:** 6 bước (chuẩn bị sheet kèm cột bắt buộc / không bắt buộc · chia sẻ cho email tài khoản dịch vụ quyền **Người chỉnh sửa** · thêm nguồn · kiểm tra · đồng bộ lần đầu · tự đồng bộ) và Lưu ý riêng từng nhóm.
- **Lỗi khóa (chốt 17/12/2026):** không còn khung đỏ "Khóa tài khoản dịch vụ lỗi" trong ô ứng dụng. Lỗi khóa chỉ hiện ở tab **Cài đặt**; dòng nguồn chỉ ghi "✖ Khóa của ứng dụng bị lỗi — xem tab Cài đặt" và chấm của tab Cài đặt chuyển đỏ. Lỗi tải dữ liệu vẫn hiện ở dòng nguồn như trên.
- **Lỗi hệ thống (chỉ hiện khi có):** khung tím "Lỗi hệ thống" (mã tra cứu, nội dung lỗi, đã hoàn tác, "Thử lại", "Chép thông tin lỗi"). **QT6 (đã chốt):** "Đã hoàn tác" = lượt đồng bộ lỗi không ghi gì vào app; mã tra cứu khớp với dòng lỗi trong log máy chủ (Render) để người sửa code tìm.

Quyết định khi viết code (phải hỏi kỹ trước khi làm):

- **Ghi vào sheet** (theo quy tắc ghi ngược ở mục 1): phiếu bảo trì tạo trong ứng dụng → thêm dòng vào sheet Lịch sử bảo trì; phiếu sửa chữa tạo trong Bảo trì → thêm dòng vào sheet Lịch sử sửa chữa; thêm thiết bị → thêm dòng vào sheet Danh sách thiết bị; sửa thiết bị, sửa / xóa lần bảo trì → chờ Admin duyệt từng dòng rồi mới ghi; **ẩn thiết bị thì không ghi**. Code ghi ngược đã có từ 23/12/2026 (`src/server/ghi_sheet/`). Riêng lần sửa chữa thêm tay thì không ghi lên Sheet (`bao-tri.md`, chốt 2a ngày 21/12/2026).
- **Luật ghi (QT4, đã chốt):** chỉ ghi từng ô của cột app quản lý, không ghi đè cả dòng. Ghi lỗi: giữ trong app, đánh dấu chờ ghi, lượt đồng bộ sau ghi lại; dòng "Ghi lên sheet" hiện số dòng chờ. ~~Cột "MÃ APP"~~: không làm, vì người dùng chốt không thêm cột nào vào Sheet (22/12, 23/12/2026); app nhận dòng theo nội dung. Sửa thiết bị mà ghi sheet lỗi: vẫn lưu trong app, đánh dấu chờ ghi (theo B5).
- Sheet Lịch sử sửa chữa (Bảo trì) và sheet của MAINTENANCE REQUIRED là 2 nơi khác nhau, **không gộp**.
- **Bỏ nhập CSV** ở trang Nhập / Xuất (`/import-export`), chỉ giữ phần xuất.
- Phần mới so với code: chấm màu trên nút ứng dụng, nhãn khớp cột, lưu danh sách lỗi của lần đồng bộ gần nhất, "Mở ô ↗", gợi ý cách sửa từng loại lỗi, danh sách thiết bị tự ẩn vì không còn trong sheet (có Hiện lại), dòng Ghi lên sheet, nội dung lỗi thật từ Google, mã tra cứu lỗi hệ thống, lưu lỗi của lần đồng bộ bấm tay, đếm số lần lỗi liên tiếp.

#### Ô MAINTENANCE REQUIRED (đã chốt)

2 khung: `NguonDuLieu_SuaChua` (bình thường), `NguonDuLieu_SuaChua_MoRong` (đã mở hướng dẫn và chi tiết lỗi). Lỗi hệ thống dùng chung khung tím của ô Bảo trì; lỗi khóa xem ở tab Cài đặt.

- **1 Google Sheet + 1 thư mục ảnh Drive** (không có "+ Thêm nguồn"). Nhóm "Google Sheet phiếu sửa chữa" và nhóm "Thư mục ảnh Google Drive", mỗi nhóm có "Hướng dẫn cài đặt ▾".
- **Dòng Sheet:** tên tab · ID · nhãn "✔ Đủ 15/15 cột" · Đã kết nối · Tự đồng bộ (+ Lần tới) · Lần gần nhất (câu kết quả như code: "N dòng ghi/cập nhật, N dòng mới nhập từ Sheet, N ảnh tải lên Drive") · Kiểm tra · Ghi lên sheet · Kiểm tra kết nối · Đồng bộ ngay · "⋯" (Sửa / Gỡ kết nối).
  - **Đổi tên nút (21/12/2026, `task-ccdc-cai-dat.md` mục 5b, đã viết code):** nút "Đồng bộ ngay" cũ tách thành hai nút **"Đồng bộ app"** (Sheet → app: nhập dòng mới do người khác nhập vào Sheet) và **"Đồng bộ sheet"** (app → Sheet: ghi yêu cầu có thay đổi, tải ảnh chờ lên Drive). Ba nút "Kiểm tra dữ liệu" · "Đồng bộ app" · "Đồng bộ sheet" nằm trong một khung viền ngay sau "Kiểm tra kết nối"; kết quả kiểm tra hiện dưới hàng nút. Hai nút đồng bộ mờ cho tới khi bấm Kiểm tra dữ liệu; sau đó "Đồng bộ app" sáng nếu Sheet có dòng mới, "Đồng bộ sheet" sáng nếu app có thay đổi chưa ghi (kể cả ảnh chờ). Tự đồng bộ theo lịch vẫn chạy cả hai chiều như cũ.
- **Dòng thư mục ảnh:** tên · ID · "xếp theo năm-tháng / mã thiết bị" · nhãn "✔ Ghi được" · "Cùng lượt đồng bộ sheet" · Tải ảnh (số ảnh chờ) · Kiểm tra kết nối · "⋯".
- **Chi tiết lỗi (ẩn sẵn):** "✖ N phiếu chưa ghi" (nội dung lỗi, nguyên nhân, ảnh hưởng, bảng phiếu chờ có "Mở phiếu", các bước sửa); "⚠ N ảnh chờ tải lên" (bảng ảnh chờ có "Xem ảnh", các bước sửa).
- **Hướng dẫn cài đặt:** 6 bước, danh sách 15 cột của mẫu, app không thêm cột (1c, 22/12/2026, `sua-chua.md` mục 4), lưu ý "sheet này khác sheet Lịch sử sửa chữa của Bảo trì".
- **Danh mục** ngay dưới bảng: thẻ Hạng mục sửa chữa dạng **bảng gọn**, mỗi hạng mục một dòng, ô nào cũng sửa được: **Tên hạng mục** (ô gõ, đổi tên được) · **Nguồn dữ liệu** (ô chọn: để trống / Danh sách thiết bị) · **Đúng tên** (ô tích, chỉ tích được khi có nguồn) · **Vị trí** (ô tích = bắt buộc vị trí) · "⋯". Mục ngừng hiện mờ, gạch ngang. Dòng cuối để thêm hạng mục mới (cùng các ô + nút Thêm). Mẫu: Âm thanh, Ánh sáng, Điện, Nước, Cơ sở vật chất, Thiết bị-CCDC-TSCĐ (nguồn Danh sách thiết bị, Đúng tên), Rèm (ngừng) — trùng danh sách trong form Báo sửa chữa (D5). **Đã bỏ thẻ Khu vực** (S3: form Báo sửa chữa không còn ô Khu vực, ô Vị trí không gợi ý). Danh mục Hạng mục **giữ ở Nguồn dữ liệu** như code (QT8).
- **Phần mới so với code:** danh sách từng phiếu / ảnh đang chờ (code chỉ đếm), "Mở phiếu", "Xem ảnh", "Gỡ kết nối", nhãn khớp cột.

#### Ô Lịch tiệc (đã chốt)

2 khung: `NguonDuLieu_LichTiec` (bình thường), `NguonDuLieu_LichTiec_MoRong` (đã mở hướng dẫn và chi tiết lỗi).

- **Lịch Banquet (Google Sheet):** **chỉ một nguồn** (QT9, đã chốt: code mỗi lần đồng bộ thay toàn bộ lịch, `src/event_visual/server/banquet.rs`), nhãn "✔ Đọc cột C–G". Đọc theo vị trí cột C ngày · D giờ · E sự kiện · F số khách · G sảnh; quyền **Người xem**; mỗi lần đồng bộ thay toàn bộ lịch. Chi tiết "⚠ N dòng bỏ qua": dòng · ô · nội dung đọc được · lỗi · cách sửa · "Mở ô ↗".
- **Mail phiếu BEO (MDaemon) (sửa 17/12/2026):** dòng Mail **chỉ còn cập nhật mail mới**: hộp thư (che bớt) · link "Cấu hình mail ở tab Cài đặt → E. Cài đặt server ↗" · nhãn "✔ [beo.np.vvk] · WP.VVK" · ô Tự quét · Lần gần nhất ("Mail tìm thấy · PDF đã đọc · Thêm mới · Ghi đè · Bỏ qua (phiếu cũ hơn)") · nút Quét mail mới. Đã bỏ nút Kiểm tra kết nối và menu "⋯" (Sửa cấu hình, Quét lại từ ngày…, Quét 3 ngày gần đây): cấu hình và kiểm tra kết nối mail nằm ở tab Cài đặt (mục E, cửa sổ `SuaCauHinhMail`). Hướng dẫn cài đặt còn 2 bước: cài đặt máy chủ mail ở tab Cài đặt · Quét mail mới / Tự quét. Chi tiết lỗi "✖ Đăng nhập thất bại" chỉ sang tab Cài đặt để sửa cấu hình, giữ nút Kiểm tra lại; "⚠ N ghi chú" của lần quét (có "Xem PDF").
- **Ghép Banquet ↔ phiếu BEO:** ngưỡng "trên 80%" · Giờ 20 · Sảnh 30 · Tên 50 · nút "⚠ Tháng M/Y: X / Y tiệc chưa có BEO" mở danh sách, mỗi tiệc có "Ghép tay".
- ~~**Phần mới so với code:** báo dòng Banquet bị bỏ qua, kiểm tra kết nối mail, tự quét mail theo lịch, lưu ghi chú lần quét, ghép tay ngay trong Nguồn dữ liệu.~~ Kiểm tra kết nối có từ TASK-218; bốn việc còn lại có code 24/12/2026 (nhánh `lich-tiec-nguon`, migration 0061: `src/event_visual/server/quet_lich.rs`, `src/event_visual/settings.rs`, `banquet.rs` `dong_bo_qua`). Bộ đọc mail (`mail.rs`) giữ nguyên cách đọc.
- **Điểm tự chọn (Claude), người dùng duyệt 24/12/2026:**
  1. Lịch tự quét ban đầu là "Chỉ khi bấm"; Admin đổi sang "Mỗi 15 phút".
  2. Hộp thư từ chối đăng nhập thì ngừng tự quét tới khi sửa cấu hình mail (hoặc bấm quét tay thành công).
  3. Giữ "Quét lại từ ngày" (thu gọn ở cuối khung) dù bản vẽ 17/12 bỏ, vì đó là cách duy nhất đọc lại mail đã quét. Bỏ nút "3 ngày gần đây".
  4. Dòng Banquet bị bỏ qua: chỉ báo dòng có tên tiệc hoặc sảnh mà ô ngày sai, hoặc trống ngày nhưng có giờ.
  5. Tiệc chưa có phiếu: cửa sổ Ghép tay mở thẳng danh sách phiếu cùng ngày (trước đây chỉ có câu báo và nút Đóng, không chọn được).
  6. Ghi chú lần quét chưa có nút "Xem PDF": app không giữ file PDF đọc lỗi.
- **Đã chốt (QT11):** có tự quét mail theo lịch; Admin sửa được cấu hình hộp thư ngay trên giao diện (mật khẩu sẽ phải lưu trong database). Chu kỳ chọn ở ô Tự đồng bộ: "Chỉ khi bấm" / "Mỗi 15 phút". Bản vẽ đã sửa theo QT9, QT11: bỏ nút "+ Thêm nguồn" ở ô Banquet khi đã có nguồn (chỉ hiện khi chưa có nguồn); thêm "Sửa cấu hình" trong menu ⋯ của ô Mail (17/12/2026: đã chuyển sang tab Cài đặt → E. Cài đặt server).

#### Ô Hồ sơ (đã chốt)

2 khung: `NguonDuLieu_HoSo` (bình thường), `NguonDuLieu_HoSo_MoRong` (đã mở hướng dẫn và chi tiết lỗi).

- **Đồng bộ vào database (người dùng 29/12/2026, thay QT12 / H6 "nhớ tạm 1 giờ"):** "Google sheet là chi mở khi đồng bộ thôi". Hồ sơ, Hướng dẫn vận hành, Trang chủ chỉ đọc bản trong database (nhóm `ho_so`, bảng `ho_so_ban_sao`). Sheet mở khi: Kiểm tra dữ liệu, Đồng bộ app, tới chu kỳ, và khi thêm hoặc gia hạn file trong app. Điểm tự chọn: chu kỳ mặc định 15 phút, đổi hoặc tắt được.
- **Google Sheet danh mục hồ sơ:** tên tab · ID · nhãn "✔ Đủ 4/4 cột bắt buộc" (Danh mục, Loại hồ sơ, Ngày kết thúc, File) · Đã kết nối · lần kiểm tra (Đọc N hạng mục, Ghi: có quyền chỉnh sửa) · Kiểm tra kết nối · "⋯" (Sửa / Gỡ kết nối). Chi tiết lỗi "✖ Ghi Sheet: mới có quyền xem" và "⚠ STT trống / trùng" (bảng dòng · ô · nội dung đọc được · lỗi · cách sửa · "Mở ô ↗").
- **Thư mục Drive gốc:** tên · ID · "Loại hồ sơ / Danh mục / file" · nhãn "✔ Đọc và ghi được" · thư mục cấp 1 · khớp tên hạng mục. Hướng dẫn có sơ đồ cây thư mục. Chi tiết "⚠ N hạng mục chưa khớp thư mục" (tên gần giống / 2 thư mục cùng tên / chưa có) có "Mở thư mục ↗".
- **Cảnh báo hạn:** Sắp hết hạn khi còn ≤ [N] ngày · Lưu.
- **Phần mới so với code:** liệt kê từng dòng STT lỗi, tìm thư mục tên gần giống, "Mở ô ↗" / "Mở thư mục ↗", lưu kết quả lần kiểm tra gần nhất.

#### Ô Năng Lượng (đã chốt)

2 khung: `NguonDuLieu_NangLuong`, `NguonDuLieu_NangLuong_MoRong`. Nội dung (5 file Google Sheet, Điều kiện kiểm tra 1–3, Ngưỡng từng số đo) ghi ở `nang-luong.md`, mục "Cài đặt › Nguồn dữ liệu › Năng Lượng". Từ 24/12/2026 có ghi ngược số nhập trong app (`nang-luong.md`).

#### Ô Dữ liệu chung (đã chốt)

Bảng dùng chung để tìm kiếm, lọc, đồng bộ, sao lưu, so sánh dữ liệu từ nhiều nguồn. Database gom mọi nguồn; khi lưu thì tách ra ghi về đúng nguồn gốc của từng dòng. Nút "Dữ liệu chung" thêm vào cuối hàng nút số 4 (sau Năng Lượng).

- **4 khái niệm:** **Nguồn** (một Google Sheet + tab) · **Danh sách** (bảng chung, bộ cột do Admin đặt) · **Ghép cột** (cột Sheet → cột Danh sách, mỗi nguồn ghép riêng) · **Mục** (một dòng, luôn nhớ nguồn và mã). Một Danh sách gom được nhiều Nguồn.
- **9 cột gốc** (mọi Danh sách đều có, không xóa được): ID Hạng mục · ID công ty (mã tài sản / ID khác nếu có) · Ngày · Dự án · Hạng mục · Loại · Tên hạng mục · Model/quy cách · Vị trí. Admin **thêm được cột riêng** (kiểu Chữ / Số / Ngày / Lựa chọn).
  - **ID Hạng mục và ID công ty đều lấy từ nguồn.** ID Hạng mục là mã dùng để đồng bộ; app kiểm tra trùng mã.
  - **Ngày:** lấy theo cột ngày mà Admin ghép từ nguồn (mỗi nguồn có thể khác).
  - **Cột bắt buộc ghép:** ID Hạng mục và Tên hạng mục. Các cột khác được "Bỏ trống" (ghép ít hơn số cột của database). Cột Sheet không ghép thì bỏ qua, không bị ghi đè.
- **Danh sách Vật tư:** 9 cột gốc + **Đơn vị tính** (Chữ) + **Số lượng** (Số).
- **Chiều đồng bộ:** mỗi nguồn chọn **Chỉ đọc** (Sheet → database) hoặc **Hai chiều**.
- **Thêm mục trong app:** người dùng **chọn nguồn để ghi vào** khi thêm (chỉ hiện nguồn Hai chiều).
- **Mã trùng** (cùng ID Hạng mục ở 2 nguồn trong một Danh sách): báo lỗi để Admin chọn **Đồng bộ theo bản này / Sửa / Xóa**.
- **Ghi ngược Sheet:** theo quy tắc E4: dòng mới chỉ thêm cuối Sheet; sửa / xóa phải Admin duyệt (ô tích từng dòng); trước khi ghi đọc lại dòng theo mã, Sheet đã bị sửa thì báo **xung đột** (Giữ bản app / Giữ bản Sheet), không ghi đè; ghi xong đọc lại để kiểm.
- **Đồng bộ vào:** xem trước (thêm / sửa / ngừng / lỗi) rồi mới ghi; ghi một lượt, lỗi giữa chừng thì giữ dữ liệu cũ; dòng bị xóa trên Sheet thì đánh dấu "Ngừng", không xóa.
- **Sao lưu:** mỗi thay đổi lưu bản cũ; khôi phục từng mục hoặc trả cả một lần đồng bộ về trước.
- **Tìm kiếm (đã chốt):** mở ô thì hiện 20 mục đầu kèm "Đang hiện 20 / N"; cuộn tới cuối thì tự tải thêm 20 mục, đến hết; gõ chữ thì lọc trong toàn bộ danh sách (không chỉ 20 mục đang hiện). Danh sách có thể tới khoảng 1 triệu dòng. [Suy luận] Cần chỉ mục cho Tên, Mã và các cột "Dùng để tìm".
- **Danh sách thiết bị** (bảng `equipment`) vẫn giữ riêng.
- **12 khung** (`ban-mau/`):
  1. `NguonDuLieu_DuLieuChung`: tổng quan, mỗi Danh sách một nhóm (số mục, số nguồn, số cột, mã trùng + Xử lý, Xem mục / Cột / + Thêm nguồn), mỗi nguồn một dòng (ghép x/y cột, chiều đồng bộ, tự đồng bộ, lần gần nhất, Đồng bộ ngay, ⋯ gồm Kiểm tra kết nối / Sửa / Gỡ kết nối); nút So sánh nguồn · Lịch sử · Chờ duyệt · + Tạo danh sách.
  2. `NguonDuLieu_DLC_TaoDanhSach`: Tạo danh sách / Cột (mẫu Vật tư).
  3. `NguonDuLieu_DLC_ThemNguon1` · 4. `NguonDuLieu_DLC_ThemNguon2` · 5. `NguonDuLieu_DLC_ThemNguon3`: Thêm nguồn 3 bước (Chọn nguồn → Ghép cột → Xem trước).
  6. `NguonDuLieu_DLC_XemMuc`: Xem mục (tìm, lọc, trạng thái Đang dùng / Trùng mã / Chờ ghi / Ngừng, Xuất, + Thêm mục).
  7. `NguonDuLieu_DLC_ThemMuc`: Thêm mục, chọn nguồn (mẫu Vật tư).
  8. `NguonDuLieu_DLC_XuLyTrung`: Xử lý mã trùng.
  9. `NguonDuLieu_DLC_DongBo`: Đồng bộ ngay, xem trước.
  10. `NguonDuLieu_DLC_SoSanh`: So sánh nguồn (Cùng mã khác giá trị · Chỉ có ở A · Chỉ có ở B · Giống nhau).
  11. `NguonDuLieu_DLC_LichSu`: Lịch sử và khôi phục.
  12. `NguonDuLieu_DLC_ChoDuyet`: **Chờ duyệt ghi Sheet dùng chung** cho Bảo trì và Dữ liệu chung (E4, J7, J8): tab Tất cả / Sửa / Xóa / Xung đột, lọc theo nhóm (Bảo trì · Dữ liệu chung), ô tích từng dòng, Duyệt ghi lên Sheet / Bỏ thay đổi. Dòng Bảo trì gồm sửa thiết bị, sửa lần bảo trì, **xóa lần bảo trì** (J7). Mở từ nút "Chờ duyệt" ở ô Dữ liệu chung và nút "Chờ duyệt ghi Sheet" ở ô Bảo trì.
- **Nút "Dữ liệu chung"** có ở hàng nút số 4 của mọi khung Nguồn dữ liệu.
- **Điện thoại:** không vẽ, theo quy định chung của Nguồn dữ liệu (mục Điện thoại bên dưới).
- **Code, chia 3 đợt:**
  - **Đợt 1 (23/12/2026, đã có):** Tạo danh sách / Cột · Thêm nguồn, Sửa nguồn 3 bước · đồng bộ Sheet → app (bấm hoặc tự động) · Xem mục (tìm, lọc, tình trạng, 50 mục một trang) · Xuất Excel / CSV · đếm mã trùng. Kiến trúc: `read.md` mục 9p.
  - **Đợt 2, phần 1 (23/12/2026, đã có trong `main`; đặt ở Tool hỗ trợ, xem `tool-ho-tro.md`):** So sánh nguồn · Lịch sử (các lần có thay đổi, xem từng lần, lịch sử một mục). Kiến trúc: `read.md` mục 9q.
  - **Đợt 2 phần 2 và đợt 3 (24/12/2026, đã có trong `main`; người dùng: "thực hiện luôn dữ liệu chung để chuẩn bị cho đợt đổi ID và tên thiết bị. ưu tiên hoàn thành"):** nguồn Hai chiều · Thêm / Sửa / Xóa mục · ghi ngược Sheet qua Chờ duyệt (tình trạng "Chờ ghi") · Mã trùng, Khôi phục bản này, Trả về trước lần này (ở Tool hỗ trợ). Kiến trúc: `read.md` mục 9t.
- **Điểm tự chọn đợt 2 phần 2 và đợt 3 (chờ người dùng duyệt):**
  1. Chỉ nguồn **Hai chiều** mới thêm, sửa, xóa, khôi phục được trong app. Nguồn Chỉ đọc: nút mờ hoặc câu báo sửa trên Google Sheet rồi đồng bộ lại.
  2. Thêm mục: có ngay trong app, app tự ghi thành dòng cuối của Sheet, không cần duyệt (theo E4).
  3. Sửa mục: thấy ngay trong app, mỗi cột đổi là một dòng ở Chờ duyệt. Xóa mục: vẫn dùng được tới khi duyệt; duyệt xong dòng trên Sheet mới mất và mục thành "Ngừng".
  4. Đồng bộ không ghi đè mục đang chờ duyệt. Đang chờ thì tình trạng hiện "Chờ ghi" (ưu tiên hơn "Trùng mã", "Ngừng").
  5. Chỉ sửa được cột có ghép với Sheet.
  6. Sửa được cả ID Hạng mục, lịch sử của mục giữ nguyên. ID mới không được trùng mục khác của nguồn đó và không có dấu `|`.
  7. Khôi phục không đổi ID Hạng mục. "Trả về trước lần này" chỉ động tới mục đổi trong lần đó, tối đa 500 mục; lần đầu đọc nguồn thì không trả về được (trước đó trống, trả về là xóa cả Sheet); thay đổi sau đó của các mục này cũng trở về theo.
  8. "Đồng bộ theo bản này" chép các cột hai nguồn cùng ghép sang nguồn Hai chiều khác; mã vẫn có ở cả hai nguồn, hiện "Giống hệt nhau".
  9. Không ghi vào tab quá 30.000 dòng. Còn việc chờ ghi thì không đổi nguồn về Chỉ đọc.
  10. Quyền mới ở Cài đặt ứng dụng › Tool hỗ trợ: "Sửa dữ liệu chung" (mã trùng, khôi phục), ban đầu chỉ Admin. Thêm / Sửa / Xóa ở Xem mục và duyệt ghi Sheet: chỉ Admin.
- **Điểm tự chọn đợt 2, phần 1 (chờ người dùng duyệt):**
  1. So sánh nguồn chỉ so hai nguồn trong app, mục đang dùng. Bản vẽ còn có "Database" và "Google Sheet hiện tại": so app với Sheet đã có ở nút Kiểm tra dữ liệu nên không làm thêm.
  2. Lần đồng bộ không có gì đổi thì không ghi vào Lịch sử (bản vẽ có dòng toàn số 0).
  3. Bảng Lịch sử thêm cột Danh sách. Điện thoại ẩn cột Danh sách và Người chạy; hai nội dung này có trong cửa sổ "Xem".
  4. "Xem" một lần hiện tối đa 100 mục; lịch sử một mục hiện tối đa 100 bản.
  5. Bấm ID Hạng mục ở Xem mục thì mở lịch sử của mục đó.
  6. Gỡ nguồn cũng là một lần trong Lịch sử, ghi "Gỡ nguồn".
  7. Mục có trước khi cập nhật bản này không có bản cũ, chỉ có dòng "Tạo mục".
  8. Bản cũ hiện giữ mãi, chưa tự xóa (đo thử: 50.000 bản cũ khoảng 15 MB).
- **Điểm tự chọn đợt 1 (chờ người dùng duyệt):**
  1. Nút giữ như các ô khác: Kiểm tra dữ liệu, Đồng bộ app, ⋯ (bản vẽ ghi "Đồng bộ ngay").
  2. Cả ô Dữ liệu chung chỉ Admin thấy và dùng.
  3. Thiếu ID Hạng mục hoặc Tên hạng mục: bỏ qua dòng đó. Trùng mã trong cùng một Sheet: giữ dòng đầu, dòng sau báo lỗi. Sai ngày / số: vẫn ghi dòng, để trống ô đó.
  4. Cột đã ghép mà Sheet không còn: dừng đồng bộ, giữ dữ liệu cũ.
  5. Nguồn có từ 20 mục đang dùng mà lượt đồng bộ sẽ ngừng hơn một nửa: phải tick xác nhận (lượt tự động thì dừng lại).
  6. Xóa nguồn: các mục của nguồn đó chuyển sang "Ngừng", không xóa.
  7. Tối đa 200.000 dòng một nguồn, 20 cột thêm một danh sách; xuất file tối đa 20.000 mục.
  8. Cột đã tạo thì không đổi kiểu được (xóa rồi thêm cột mới). Cột mới thêm chỉ có dữ liệu sau khi ghép cột và đồng bộ lại.
  9. "Kiểm tra kết nối" ở bước 1 không ghi số dòng (bản vẽ có): số dòng đúng hiện ở bước 3, sau khi đọc cả tab.
  10. Bảng ở Xem mục thu gọn khi mở trang (nút Hiện ▾), theo quy định chung.

#### Tab Cài đặt (chốt 17/12/2026)

Chỉ Admin thấy. Tab nằm sau nút "Dữ liệu chung" ở hàng nút số 4 của mọi khung Nguồn dữ liệu (trước tên là "Cài đặt khóa"); chấm màu: xanh = ổn, đỏ = có khóa lỗi.

- **File .env chỉ còn 3 biến:** `DATABASE_URL` (database chính), `ADMIN_USERNAME`, `ADMIN_PASSWORD` (tạo Admin đầu tiên). Khóa Google, địa chỉ các database khác, cấu hình mail nhập ở tab này, cất trong database chính (không mã hóa, đã chốt), phần bí mật **không hiển thị lại** sau khi lưu. Các biến kỹ thuật (`APP_ENV`, `COOKIE_SECURE`, `TRUST_PROXY`, `CLIENT_IP_HEADER`, `CSP_MODE`, `RUST_LOG`, `DB_IDLE_TIMEOUT_SECS`) ghi cố định trong code theo giá trị đang chạy trên Render. Không dùng file khóa mã hóa trên GitHub, không thêm `APP_SECRET_KEY`.
- **Chỉ admin gốc** (tài khoản trùng `ADMIN_USERNAME` trong `.env`) thấy nút và tab Cài đặt; admin khác thấy chấm màu, dòng báo lỗi khóa, và chữ "báo admin gốc sửa ở tab Cài đặt" thay cho link (người dùng duyệt 19/12/2026; chi tiết `read.md` mục 9f).
- **Các mục đặt chữ A–G** (F, G ở các dòng dưới)**:** A. Khóa Google (Service Account) · B. Cài đặt ứng dụng dùng khóa · C. Database · D. Cài đặt database cho dữ liệu · E. Cài đặt server. Mỗi mục có nút **Ẩn ▴ / Hiện ▾** (điện thoại chỉ có ký hiệu ▴ / ▾). Mở trang thì **mọi mục đều thu gọn**, không nhớ trạng thái lần trước.
- **F. Google Drive nhận ảnh, hồ sơ** (người dùng chốt 27/12/2026: hai cách chạy song song, admin chọn người dùng theo cách nào): admin gốc chọn file JSON của OAuth client loại Web application, kết nối **Tài khoản chung** (Google của admin gốc), chọn cách cho mọi người và chọn riêng từng người. *Tài khoản chung*: file là của admin gốc, người dùng không phải kết nối. *Tài khoản riêng*: file tính vào Google của người gửi, họ bấm Kết nối ở Tài khoản của tôi. Điểm tự chọn: mặc định là tài khoản chung; đổi là lưu ngay; người dùng tài khoản riêng mà chưa kết nối thì file chờ trong app, không mượn tài khoản chung; tìm và tạo thư mục vẫn dùng khóa Service Account; thay mã khác thì mọi người phải kết nối lại; ngắt kết nối không xóa file đã gửi. Link quyền riêng tư cho Google: `/quyen-rieng-tu`. Code: `src/server/gui_drive.rs`, migration 0076, 0078.
- **G. Bot Zalo** (người dùng chốt 29/12/2026: bot miễn phí; chỉ người có tài khoản app, xem đúng quyền; hỏi theo mẫu câu, số lấy từ database, không dùng AI; gắn bot và thêm người ngay trên giao diện app). Code: `src/server/zalo/`, bảng `zalo_bot`, `zalo_nguoi` (migration 0093).
  - Admin gốc dán **Bot Token**, bấm Lưu: app hỏi Zalo tên bot rồi báo địa chỉ `/zalo/webhook` của mình. Token không hiển thị lại, không ghi log. Zalo chỉ gửi tin tới địa chỉ https nên bot chỉ trả lời ở app trên mạng; mở ở máy local thì chỉ kiểm được token.
  - Ai nhắn bot lần đầu thì vào danh sách **Chờ thêm** kèm mã 4 số bot đã báo cho người đó (tên Zalo có thể trùng). Admin gốc chọn tài khoản app, bấm Thêm. **Một lần cho mỗi người**, sau đó hỏi mãi.
  - Mỗi câu hỏi xét lại tài khoản và quyền lúc đó: khóa tài khoản hoặc bỏ quyền thì bot thôi trả lời phần đó.
  - Câu hỏi: việc hôm nay · tiệc hôm nay / ngày mai / tuần này / tuần sau / 31/12 · phiếu chưa sửa · bảo trì trễ · tồn + tên, mã vật tư · vật tư sắp hết · hồ sơ sắp hết hạn · thiết bị + tên, ID · điện nước · trợ giúp.
  - **Điểm tự chọn:** mã 4 số để đối chiếu; người lạ nhắn dồn dập thì 10 phút mới được trả lời lại một lần, tối đa 100 người chờ (bot miễn phí có giới hạn số tin); tiệc lấy theo Lịch tuần (phiếu BEO); kể tối đa 10 vật tư, thiết bị một lần; tin dài quá 2000 ký tự thì ghi "còn N dòng, xem trong app"; gỡ bot vẫn giữ người đã thêm.
  - **Nội dung bot trả lời và gửi** (người dùng yêu cầu 31/12/2026). Code: `src/server/zalo/noi_dung.rs`, `noi_dung_zalo.rs`, bảng `zalo_noi_dung` (migration 0096). Câu hỏi có lời trả lời riêng ở `api::zalo::BOT_CO`, các bảng ở `server/zalo/bang.rs::moi_bang`; mục G và câu "trợ giúp" cùng đọc hai chỗ đó.
    - Mỗi nội dung có công tắc (tắt = bot không trả lời câu đó, không kể ở "trợ giúp"; báo cáo tự gửi vẫn theo nội dung đã chọn trong báo cáo) và nút **Chọn chi tiết**: bỏ tích chi tiết nào thì bot không gửi phần đó, cả khi trả lời lẫn trong báo cáo tự gửi.
    - **Chi tiết tiệc (phiếu BEO):** "beo hôm nay", "beo 31/12 felix", "beo + tên tiệc" (không nói ngày thì tìm 60 ngày tới). Khớp một phiếu thì gửi đủ, dài quá 2000 ký tự thì tách nhiều tin; khớp nhiều phiếu thì kể danh sách, gõ thêm "số 1", "số 2". Cần quyền Xem phiếu BEO / layout. **Chi tiết phiếu sửa chữa:** "phiếu + mã", cả phiếu đã đóng.
    - **Hỏi thử:** gõ câu hỏi trong app, xem đúng tin bot sẽ trả lời theo quyền của mình, không gửi vào Zalo.
    - Khoảng ngày bot hiểu: hôm nay, ngày mai, N ngày tới (tính cả hôm nay), N tuần tới, thứ, cuối tuần, tuần này / sau, tháng này / sau / tháng N, từ ngày đến ngày; dài nhất 62 ngày. Có nói ngày mà không hiểu thì hỏi lại, không tự lấy hôm nay.
  - **Tra bảng** (người dùng yêu cầu 31/12/2026: "tôi muốn trong app có thông tin gì thì bot có thể trả lời thông tin đó"). Code: `src/server/zalo/bang.rs`.
    - Gõ tên bảng, thêm ngày hoặc kỳ, thêm chữ cần tìm: "điện hôm qua", "kế hoạch bảo trì tuần sau", "lịch sử bảo trì máy lạnh", "lịch sử sửa chữa quý 4", "phiếu báo tháng này" (cả phiếu đã đóng), "lịch tháng 1 felix", "ccdc hôm nay", "danh sách vật tư", "nhập xuất bóng đèn", "kiểm kê tháng này", "hồ sơ thang máy", "hướng dẫn máy phát", "danh sách báo cáo", tên thẻ tự tạo, "dữ liệu chung + tên danh sách".
    - Số lấy từ bảng xuất file của chính thẻ đó, đúng quyền xem của người hỏi. Thêm thẻ tự tạo hay danh sách Dữ liệu chung thì bot có ngay, không phải sửa code. Thêm bảng khác: thêm một dòng ở `moi_bang`.
    - Mỗi bảng có công tắc và **Chọn chi tiết** (các cột của bảng). Bảng tự tạo đổi tên cột thì cột mới được gửi, phải bỏ tích lại.
    - Nhiều dòng thì gửi 10 dòng một trang; thêm "trang 2" để xem tiếp, "dòng 3" để xem đủ một dòng.
    - **Điểm tự chọn:** không nói ngày thì lấy 30 ngày qua, có chữ cần tìm thì 12 tháng qua (kế hoạch bảo trì: tháng này, có chữ cần tìm thì 12 tháng tới); dài nhất 12 tháng; thẻ tự tạo có tên trùng câu có sẵn, hoặc tên một, hai chữ mà bot đã hiểu theo nghĩa khác, thì gõ thêm chữ "thẻ"; ảnh, file chỉ báo có hay không, mở trong app. Tài khoản, nhật ký, khóa Google, cài đặt không đưa ra bot vì là thông tin bảo mật.
  - **Báo cáo tự gửi** (người dùng chốt 29/12/2026: "1a, miễn phí" = tin chữ, Render gói miễn phí). Admin gốc tạo bao nhiêu báo cáo cũng được; mỗi báo cáo gồm tên, **nội dung** (năng lượng, việc cần xử lý, tiệc, phiếu chưa sửa, bảo trì trễ, vật tư sắp hết, hồ sơ sắp hết hạn), **lịch** (hằng ngày / hằng tuần / hằng tháng, giờ Việt Nam), **người nhận** (chọn trong người đã thêm vào bot), công tắc bật / tắt. **Xem trước** hiện đúng tin sẽ gửi, **Gửi thử cho tôi** gửi vào Zalo của người bấm. Code: `src/server/zalo/bao_cao.rs`, lời phần năng lượng `src/nang_luong/tin.rs`, bảng `zalo_bao_cao`, `zalo_bao_cao_nguoi` (migration 0094).
    - Mỗi người chỉ nhận phần mình có quyền xem lúc gửi; không có quyền phần nào hoặc tài khoản đã khóa thì không gửi, kết quả ghi ở dòng "Gần nhất".
    - Năng lượng: gửi hằng ngày nói về ngày có số gần nhất trong 7 ngày, so với hôm trước, kèm lũy kế tháng; hằng tuần cộng 7 ngày tới hôm qua, so với 7 ngày trước đó; hằng tháng là cả tháng trước, so với tháng trước nữa. Kèm số bất thường và ngày chưa nhập. Đồng hồ không có số nào thì không nhắc.
    - App phải đang chạy mới gửi đúng giờ. Render miễn phí ngủ khi không ai mở app: tới lúc thức dậy mới gửi, ghi "Gửi trễ, hẹn lúc…"; ngủ qua nhiều lượt chỉ gửi một tin. Mỗi lượt được giành trong database trước khi gửi nên hai bản app cùng chạy không gửi đôi.
    - **Điểm tự chọn:** gửi lỗi thì không tự gửi lại (tránh nhận hai lần), ghi lý do ở "Gần nhất"; trễ quá 10 phút mới ghi là trễ; tiệc gửi hằng tuần, hằng tháng lấy 7 ngày từ hôm gửi; tháng ngắn thì ngày 29 đến 31 gửi vào ngày cuối tháng; tin quá 2000 ký tự thì tách thành nhiều tin.
  - **Tự báo khi có thay đổi** (người dùng yêu cầu 31/12/2026: "Không chỉ là tự báo phiếu mới mà có thể báo luôn lịch tiệc mới, beo mới cập nhật, tức là app có thay đổi mới đều có thể báo được ( nhưng phải do người dùng chọn nội dung)"). Code: `src/server/zalo/tu_bao.rs`, `tu_bao_zalo.rs`, bảng `zalo_tu_bao`, `zalo_tu_bao_nguoi`, `zalo_tu_bao_nhom`, `zalo_tu_bao_moc` (migration 0098).
    - Admin gốc tạo bao nhiêu mục báo cũng được. Mỗi mục: tên, **nội dung** (phiếu BEO và mọi bảng bot tra được, gồm thẻ tự tạo, Dữ liệu chung; có ô Tất cả), **báo khi** có dòng mới / được sửa / bị xóa, người nhận, nhóm nhận, bật tắt.
    - Cách bot biết: app nhớ bảng ở lần đọc trước, đọc lại sau mỗi lần có người lưu hoặc sau lượt đồng bộ nền (Google Sheet, quét mail), dòng nào khác thì báo. Một cách cho mọi bảng, thêm thẻ mới không phải viết thêm code. Dòng sửa thì ghi rõ cột nào, trước → sau; ô dài (thực đơn) thì kể câu thêm, câu bớt.
    - Mỗi người chỉ nhận dòng mình xem được trong app; nhóm theo quyền admin gốc lưu mục sau cùng. Cột đã bỏ tích ở Chọn chi tiết thì không gửi, và chỉ đổi cột đó thì không báo.
    - **Điểm tự chọn:** gom các thay đổi trong khoảng 20 giây vào một tin; lượt đồng bộ nền thì so lại cách nhau ít nhất 4 phút; vừa bật thì chỉ nhớ, không báo những gì đã có; sang tháng mới không báo cả bảng; đổi tên cột thì nhớ lại từ đầu; mỗi loại kể 10 dòng, còn lại ghi số dòng; dòng bị xóa chỉ báo cho người xem được cả bảng. Phiếu, lịch sử, nhập xuất, thẻ tự tạo theo dõi 3 tháng gần nhất theo ngày của dòng; lịch tiệc, BEO theo dõi 12 tháng tới; năng lượng 2 tháng; kế hoạch bảo trì 2 tháng; CHECKS-CC-DC, kiểm kê: ngày, tháng hiện tại. Báo sau khoảng 20 giây cộng thời gian đọc các bảng đã chọn (đo ở máy thử, database xa 200 ms mỗi lượt: chọn hết 22 nội dung thì 53 giây, 3 nội dung thì 20 giây). App ngủ thì tới lúc thức dậy mới so và báo.
  - **Nhóm** (người dùng chốt 30/12/2026: "Đồng ý. Riêng mục 4 thì cần chỉ định người gọi dc"). Code: `src/server/zalo/nhom.rs`, bảng `zalo_nhom`, `zalo_nhom_goi`, `zalo_bao_cao_nhom` (migration 0095).
    - Trưởng nhóm xác nhận cho bot vào nhóm (quy định của Zalo). Có người nhắc tên bot thì bot báo mã 4 số, nhóm hiện ở **Nhóm chờ thêm**. Admin gốc duyệt trong app, đặt tên nhóm.
    - **Không phải nhắn riêng cho bot** (người dùng chốt 30/12/2026): ai gõ @tên bot trong nhóm thì hiện tên ở danh sách của nhóm, chờ cho phép. Admin gốc chọn **Cho phép gọi** hoặc **Không cho gọi** (người dùng 31/12/2026: "1 là cho phép goi, 2 là không. sao lại có tên tài khoản ở đây"); không cho thì bot im. Được gọi trong nhóm không có nghĩa là hỏi riêng được, hỏi riêng vẫn phải thêm ở Chờ thêm.
    - Trong nhóm bot **chỉ trả lời người được cho phép**, theo quyền của admin gốc đã cho phép (điểm tự chọn, giống báo cáo gửi vào nhóm: cả nhóm cùng thấy câu trả lời); ai khác gọi, kể cả admin gốc chưa tự cho phép mình, thì bot im. Cả nhóm thấy câu trả lời, form có ghi.
    - Báo cáo tự gửi chọn được **nhóm nhận**; form ghi "Cả nhóm sẽ thấy nội dung này". Nhóm nhận đúng các phần đã tick, theo quyền của admin gốc lưu báo cáo sau cùng.
    - **Chưa xác minh:** hạn mức gói miễn phí 3 nhóm, 50 người, 3.000 tin mỗi tháng (đọc từ một dự án mã nguồn mở, trang của Zalo không mở được từ máy viết code).
  - **Zalo thật:** ảnh người dùng gửi 31/12/2026 cho thấy bot nhận và trả lời được trong nhóm. Cách gọi Zalo đọc từ thư viện mã nguồn mở, trang tài liệu của Zalo không mở được từ máy viết code.
- **Nhật ký:** thêm, thay, xóa khóa; đổi khóa cho ứng dụng; thêm, xóa database; chuyển dữ liệu; xóa bản cũ; sửa cấu hình mail đều ghi vào Nhật ký thay đổi.

**A. Khóa Google**
- Bảng, mỗi khóa một dòng: Tên khóa (nhãn "Mặc định") · Email (nút chép) · Trạng thái (✔ Kết nối được / ✖ Lỗi + thời điểm) · Ứng dụng dùng · Tải lên (ngày, người) · Kiểm tra · Thay khóa · "⋯" (Đổi tên khóa / Đặt làm mặc định / Xóa khóa). Nút "+ Thêm khóa".
- **Khóa Mặc định:** luôn có đúng một. Chỉ có một khóa thì khóa đó tự là Mặc định. Không xóa được khóa Mặc định cho đến khi đặt khóa khác làm Mặc định.
- **Thêm / Thay khóa:** nhập Tên khóa, chọn **Tải file .json** hoặc **Dán nội dung**; app đọc thử và hiện email trước khi lưu ("Lưu và kiểm tra"). Báo lỗi và khóa nút Lưu khi: sai loại file · không phải JSON · không phải khóa `service_account` · thiếu `private_key` hoặc `client_email` · email đã có trong bảng · Google từ chối khóa.
- **Xóa khóa:** hộp xác nhận ghi email, các ứng dụng đang dùng khóa sẽ chuyển về khóa Mặc định, cảnh báo phải chia sẻ Sheet / Drive của các ứng dụng đó cho email của khóa Mặc định. Khóa bị xóa khỏi app, không lấy lại được (khóa trên Google Cloud vẫn còn).
- **Khóa lỗi:** dòng khóa ghi "✖ Lỗi từ …", nút Thay khóa nổi bật; khối chi tiết: lần xảy ra, số lần đồng bộ thất bại · nội dung lỗi thật từ Google · ứng dụng bị ảnh hưởng (dữ liệu đã có vẫn xem được) · 3 bước sửa · lưu ý đổi email thì phải chia sẻ lại.

**B. Cài đặt ứng dụng dùng khóa:** chọn khóa theo từng ứng dụng (Bảo trì · MAINTENANCE REQUIRED · Lịch tiệc · Hồ sơ · Năng Lượng · Dữ liệu chung); mọi nguồn trong một ứng dụng dùng chung khóa đã chọn.

**C. Database** (mục đích: tăng dung lượng cho dự án lớn bằng nhiều database)
- Database chính lấy từ `DATABASE_URL`, giữ tài khoản, nhật ký, danh sách database và khóa; không xóa được, không đổi địa chỉ ở đây.
- Bảng, mỗi database một dòng: Tên (nhãn "Chính") · Máy chủ + nhà cung cấp (không hiện mật khẩu) · Trạng thái · Dung lượng · Nhóm dữ liệu · Kiểm tra · "⋯" (Đổi tên / Xóa database; chỉ xóa được khi không còn nhóm dữ liệu; database chính không có Xóa). Nút "+ Thêm database".
- **Dung lượng tự quét**, không nhập tay, không riêng Neon: "đã dùng" quét được với mọi Postgres; giới hạn của gói đọc được thì hiện thanh "X / Y · %", không đọc được thì ghi "Không rõ giới hạn".
- **Thêm database:** Tên (tự đặt, đổi được) · Địa chỉ kết nối `postgresql://…` (mật khẩu che) · kết quả kiểm tra (kết nối, máy chủ, nhà cung cấp, dung lượng) · Hủy / Lưu và kiểm tra. Database mới chưa có nhóm nào.
- **Quy tắc đợt 1 (người dùng duyệt 19/12/2026):** mở danh sách thì database nào quét đã quá 1 giờ được kiểm tra lại ở phía sau (lần mở sau mới thấy số mới) · thanh dung lượng dưới 80% xanh `#2f8f57`, 80–94% vàng `#c98a14`, từ 95% đỏ `#b42318` · dòng database chính hiện các nhóm đang có, database thêm vào ghi "Chưa có dữ liệu" · địa chỉ không kết nối được thì không lưu · database chính không đổi tên, không xóa · hộp Xóa ghi rõ dữ liệu trên máy chủ vẫn còn · giới hạn Neon đọc từ `neon.max_cluster_size`, không đọc được thì "Không rõ giới hạn" [chưa kiểm trên Neon thật].
- **Thời gian chờ kết nối (người dùng duyệt 19/12/2026):** mỗi database một số riêng, sửa ở "⋯" → "Sửa thời gian chờ (N giây)"; database chính chỉ có mục này trong "⋯". Mặc định 15 giây, cho phép 5–120. Dùng cho nút Kiểm tra và quét dung lượng; không đổi thời gian chờ 20 giây khi app chạy bình thường (`src/server/db.rs`). Lưu: cột `timeout_secs` của `data_databases`; database chính ở `server_settings` (kind `main_database`), migration `0031_database_timeout.sql`. Mỗi lần đổi ghi vào Nhật ký thay đổi.
- **Code (đợt 1, nhánh `quan-tri-database`):** bảng `data_databases` (`migrations/0030_data_databases.sql`) · máy chủ `src/server/databases/` (`url.rs` đọc địa chỉ, `probe.rs` kết nối và quét dung lượng, `store.rs` thêm/đổi tên/xóa/kiểm tra) · server fn `src/api/databases.rs` · giao diện `src/components/settings/nguon_du_lieu/cai_dat/database/` (`mod.rs` bảng, `hang.rs` dòng máy tính, `the.rs` thẻ điện thoại, `menu.rs` nút ⋯, `them.rs` hộp Thêm, `doi_ten.rs`, `xoa.rs`, `thoi_gian_cho.rs`, `kiem_tra.rs`, `chung.rs` màu thanh và ô dung lượng). Địa chỉ kết nối chỉ đọc khi kết nối, không trả về trình duyệt, không ghi log, không ghi nhật ký.

**D. Cài đặt database cho dữ liệu**
- Chọn database theo **nhóm dữ liệu**. Nhóm có sẵn theo ứng dụng, **đổi tên được** (✎): Danh sách thiết bị · Lịch sử bảo trì · Lịch sử sửa chữa (Bảo trì) · Phiếu yêu cầu (MAINTENANCE REQUIRED) · Tiệc (Lịch tiệc) · Hồ sơ · Hướng dẫn vận hành (Hồ sơ) · Số liệu năng lượng (Năng Lượng) · Bảng dùng chung (Dữ liệu chung). Dòng Hệ thống (tài khoản, nhật ký, khóa) luôn ở database chính.
- **Chuyển dữ liệu** (nút ở mỗi nhóm): chọn database đích, báo đủ chỗ và dung lượng sau khi chuyển. App **chép** sang database mới, so số dòng hai bên; đủ thì nhóm đổi sang database mới. Thiếu thì xóa bản chép dở và chép lại từ đầu, tối đa 3 lần; vẫn thiếu thì dừng, nhóm vẫn ở database cũ, hiện lỗi có mã tra cứu và nút Thử lại. Trong lúc chuyển, ứng dụng của nhóm đó chỉ xem; đóng hộp thì việc chuyển vẫn chạy, không có nút dừng giữa chừng.
- **Bản cũ giữ lại** ở database cũ đến khi người dùng bấm "Đã kiểm tra, xóa bản cũ" và tích "Tôi đã kiểm tra…" trong hộp xác nhận; xóa rồi không lấy lại được.
- **Code (đợt 2, nhánh `quan-tri-database`, người dùng duyệt 19/12/2026):** dưới tên nhóm có dòng chữ nhỏ là tên bảng; hộp ✎ hiện mã nhóm cố định, tên bảng, tên gốc, ô tên tối đa 60 ký tự, không trống, không trùng nhóm khác, nút "Về tên gốc". Tên mới hiện cả ở chip mục C. Dòng Hệ thống không đổi tên, ghi "Luôn ở database chính". (Đợt 2: nút "Chuyển dữ liệu" mờ; đợt 3–4 thay bằng mục dưới.) Bảng tra mã nhóm ↔ bảng ↔ thư mục code: `read.md` mục 9g. Code: danh sách `GROUPS` ở `src/api/databases.rs`, máy chủ `src/server/databases/groups.rs`, giao diện `src/components/settings/nguon_du_lieu/cai_dat/nhom_du_lieu/`, bảng `data_groups` (migration `0032_data_groups.sql`).
- **Code (đợt 3–4, nhánh `chuyen-du-lieu`, chờ người dùng duyệt):** chỉ nhóm **Tiệc** và **Hồ sơ** chuyển được; nhóm khác nút mờ kèm lý do (khóa ngoại / câu lệnh chung với nhóm khác, hoặc chưa có bảng), bảng lý do ở `read.md` mục 9h. Hộp Chuyển dữ liệu, Đang chuyển (chỉ nút Đóng, không ×, hỏi máy chủ 2 giây một lần), Lỗi (Chép thông tin lỗi / Đóng / Thử lại, mã tra cứu), báo "✔ Đã chuyển…" trên mục C, chip "(bản cũ)" ở mục C, dòng nhóm có "Bản cũ ở … · chờ kiểm tra" và nút "Đã kiểm tra, xóa bản cũ", hộp Xóa bản cũ (ô tích bắt buộc). Trong lúc chuyển dòng nhóm hiện "⟳ Đang chuyển sang … · %" và nút "Xem tiến độ"; sau lần lỗi có "✖ Lần chuyển lúc … không thành công · Xem lỗi". Chỉ xem: máy chủ từ chối ghi của nhóm đó (giao diện Lịch tiệc, Hồ sơ chưa ẩn nút, bấm thì báo lỗi). Code: `src/server/databases/{routing,transfer}.rs`, giao diện `cai_dat/nhom_du_lieu/{chuyen,dang_chuyen,buoc,xoa_ban_cu}.rs`, migration `0033_data_transfers.sql`.
- **Người dùng trả lời câu hỏi đợt 3–4 (19/12/2026):**
  - #1 (a): giữ không cho chuyển 4 nhóm Thiết bị, Lịch sử bảo trì, Lịch sử sửa chữa, Phiếu yêu cầu.
  - #2 (a): mỗi lần khởi động, app tự kiểm và bổ sung phần cập nhật còn thiếu ở database phụ. Code chưa có.
  - #3 (a): lúc xóa bản cũ mà số dòng hai bên khác nhau thì chỉ hiện để xem, vẫn cho xóa.
  - #4 (a): trong lúc chuyển chỉ máy chủ chặn ghi, không ẩn nút trong Lịch tiệc, Hồ sơ.
  - #5 (b): bản cũ trên database chính xóa cả bảng. Code hiện chỉ xóa dữ liệu, chưa sửa.
  - 10 điểm tác vụ ngầm tự chọn (đích có sẵn bảng thì từ chối; còn bản cũ thì không chuyển mới; tiến độ 0–45–90–95%; link "Xem lỗi"; báo "Đã chuyển…" suốt lúc giữ bản cũ; hộp Đang chuyển không có ×; chặn tải file Hồ sơ, quét mail, đồng bộ Banquet khi chuyển; không đọc được địa chỉ thì app dừng; database phụ tối đa 5 kết nối, chờ tối thiểu 20 giây; chặn ghi đúng với một tiến trình): người dùng duyệt hết.
- **Code (khung 1, nhánh `chuyen-du-lieu`, chờ người dùng duyệt):** làm câu #2 (a) và #5 (b) ở trên.
  - **Dòng lỗi cập nhật ở mục D phải ghi rõ lỗi ở đâu (người dùng yêu cầu 19/12/2026, điểm 8):** mỗi dòng một ý — "Ở:" database (tên, không có địa chỉ) · "File:" đường dẫn `migrations_nhom/<nhóm>/<số>_<tên>.sql`, kèm "dòng N" khi Postgres báo vị trí · "Bước:" bước đang làm (kết nối database, kiểm file đã chạy, kiểm đủ bảng, chạy lệnh trong file, ghi nhận bản cập nhật) · "Lỗi:" nguyên nhân. Log máy chủ ghi cùng nội dung kèm mã tra cứu.
  - Bản cập nhật cấu trúc theo nhóm: thư mục `migrations_nhom/<mã nhóm>/NNNN_ten.sql` (có `tiec`, `ho_so`); `migrations/` từ bản 0034 chỉ dùng cho phần điều khiển. Mỗi database ghi bản đã chạy vào bảng `_nhom_migrations` (database chính: migration `0034_nhom_migrations.sql`, thuộc nhóm Hệ thống; database phụ: app tạo khi cần). Cấu trúc hiện có là bản số 1 (file 0001 chỉ chú thích, chỉ ghi nhận khi đủ bảng).
  - Mỗi lần khởi động, app chạy bản còn thiếu trên database đang giữ nhóm (chính hoặc phụ), mỗi bản một transaction, kiểm checksum bản đã chạy. Lỗi thì app vẫn chạy, nhóm đó chỉ xem; dòng nhóm ở mục D hiện "✖ Chưa cập nhật được cấu trúc dữ liệu, nhóm đang chỉ xem · Mã tra cứu U-…" và nguyên nhân; nhóm đó không chuyển dữ liệu được cho đến khi sửa và khởi động lại.
  - Chuyển dữ liệu chép luôn bản ghi cập nhật của nhóm sang đích; xóa bản cũ/bản chép dở xóa cả bảng (cả trên database chính) và bản ghi cập nhật của nhóm ở database đó. Đích là database chính: bảng có sẵn phải trống, app xóa rồi tạo lại theo cấu trúc nguồn.
  - Code: `src/server/databases/group_migrations.rs`, `build.rs` (gói file vào bản chạy), chi tiết `read.md` mục 9i.
- **Nhóm mới "Kho CC-DC cho sự kiện" (`kho_cc_dc`, app Lịch tiệc, nhánh `checks-cc-dc`, 19/12/2026; người dùng duyệt 11a):** bảng `ccdc_thiet_bi`, `ccdc_tieu_chuan`, `ccdc_tieu_chuan_so_luong`, `ccdc_sanh`. Nhóm này **chuyển được** như Tiệc, Hồ sơ. Khác nhóm cũ: file `migrations_nhom/kho_cc_dc/0001_tao_bang.sql` **tạo bảng** (`CREATE TABLE IF NOT EXISTS`), nên database chính lẫn database phụ mới đều tự có bảng khi khởi động. Quy tắc trong code: bản số 1 chỉ kiểm tra (không chạy) khi file chỉ có chú thích; có câu lệnh thì chạy như bản thường. Bảng người được sửa `ccdc_nguoi_sua` thuộc nhóm Hệ thống (database chính, migration `0035_ccdc_nguoi_sua.sql`). Chi tiết `read.md` mục 9j.
- **Logic database chính – database phụ (người dùng chọn trên bảng "Chốt logic database chính – database phụ", 19/12/2026; đã có code, xem "Code Phần 2" bên dưới):**
  - Database chính chỉ giữ phần điều khiển: người dùng, phân quyền, cài đặt, sổ địa chỉ, địa chỉ database phụ, nhật ký thay đổi. Mọi nội dung nằm ở database phụ.
  - Khởi động nạp sổ địa chỉ và quyền vào bộ nhớ; mỗi thao tác đi thẳng tới database phụ.
  - Giữ sẵn kết nối (tối đa 5 mỗi database); mọi database cùng khu vực với Render; hỏi song song; đọc theo lô.
  - Không giữ database phụ luôn thức (chọn b).
  - Tra cứu chéo: đọc theo ID rồi ghép trong app, kèm bản sao tra cứu (vài cột hay dùng) ở mỗi database phụ (chọn a). Tìm kiếm nhiều database: hỏi song song, gộp theo ID.
  - ID duy nhất trên mọi database (chọn a). Ghi chú của người dùng: file danh sách (danh sách thiết bị, vật tư tồn kho, tài sản cố định, hồ sơ) là file chính; các file liên quan phải lấy ID từ file này. Ý tưởng: danh sách thiết bị của các bộ phận về một database, vật tư về một database riêng, lịch sử về các database riêng.
  - Mỗi lần ghi chỉ ghi vào một database.
  - Mục "không dùng khóa ngoại giữa hai database, app tự kiểm ID": người dùng chọn Bỏ, rồi làm rõ (19/12/2026, chọn a): mỗi dòng có một cột ẩn (cột ảo) để xác minh và để nối dữ liệu giữa các database; hiển thị là ID do người dùng lập. Khi lập hoặc sửa, app kiểm trùng và kiểm ID không tồn tại (từ chối). Mỗi database danh sách giữ và kiểm trùng ID của mình. Liên kết nối bằng cột ẩn, nên đổi ID hiển thị chỉ sửa một chỗ (database danh sách và bản sao tra cứu), mọi nơi hiện theo ID mới.
    - Cột ẩn chỉ có trong database của app: không ghi lên Google Sheet, không hiện ở bất kỳ file xuất nào, để người dùng khác không sửa hoặc xóa được (19/12/2026). Cần code chính xác ở phần đồng bộ Sheet.
    - Đồng bộ Sheet khi không có cột ẩn (19/12/2026): (1a) ID bị sửa trên Sheet → app không tự xử lý, đưa vào "Chờ duyệt" để admin chọn đổi mã hay thiết bị mới; (2b) dòng bị xóa trên Sheet mà còn nơi dùng tới → app không xóa ở app, chỉ báo admin, Sheet để nguyên; (3a) Sheet có hai dòng trùng ID → app không nhận cả hai, báo admin, các dòng khác vẫn đồng bộ.
    - Ghi cả hai chiều (Sheet → app, app → Sheet) không được ghi đè; chỉ được thêm mới hoặc sửa (19/12/2026). "Ghi đè" = xóa rồi viết lại cả bảng/cả dòng (không được); "sửa" = chỉ đổi những ô có thay đổi (người dùng xác nhận 1a). Hai bên cùng sửa một ô giữa hai lần đồng bộ → ô đó vào "Chờ duyệt" để admin chọn, các ô khác vẫn đồng bộ (2a).
  - Xóa dữ liệu đang được nơi khác tham chiếu: không cho xóa (chọn b).
  - Test bắt buộc: tra cứu khi dữ liệu ở nhiều database phải giống hệt khi chung một database.
  - Chia database (19/12/2026): Tài sản cố định, Hồ sơ, Tiệc mỗi thứ một database riêng do người dùng quy định; mỗi loại lịch sử (bảo trì, sửa chữa, phiếu yêu cầu…) lưu ở database lịch sử riêng của loại đó; Kho CC-DC là database riêng (không gộp vào Vật tư).
- **Phần 2 – chuyển được mọi nhóm (người dùng chọn trên bảng "Phần 2 database – bảng đánh giá câu hỏi", 20/12/2026):**
  - Phạm vi: A1 (a) làm 5 khung theo thứ tự 2.1 nền chung → 2.2 Lịch sử sửa chữa → 2.3 Phiếu yêu cầu → 2.4 Lịch sử bảo trì → 2.5 Danh sách thiết bị + đồng bộ Sheet · A2 (a) nhóm Hệ thống luôn ở database chính, nhóm khác đọc tên người, bộ phận từ đó · A3 (b) chọn database bắt buộc theo sơ đồ đã chốt (ghi chú: "nhằm đảm bảo dữ liệu đúng database người dùng quy định") · A4 (b) mỗi database phụ chỉ giữ một nhóm (database chính không tính).
  - Liên kết: B1 (a) gỡ hẳn khóa ngoại giữa 2 nhóm khác nhau, app tự kiểm ID · B2 (a) giữ khóa ngoại trong cùng một nhóm · B3 (b) kiểm thiết bị tồn tại bằng bản sao tra cứu ở database đang ghi · B4 (a + ghi chú) một database không trả lời khi xóa thiết bị: báo cho người dùng để người dùng quyết định · B5 (a) vẫn cho ẩn, chỉ chặn xóa hẳn · B6 (b) cho xóa tài khoản, lịch sử hiện "Tài khoản đã xóa", kèm thông báo tài khoản … đã bị xóa · B7 (a) bộ phận chỉ ngưng, không xóa · B8 (a) dữ liệu lệch: báo danh sách cho admin, không tự sửa · B9 (a) dùng lại cột ẩn đang có (mã UUID); cột ẩn được hiện ở database, không hiện ở Google Sheet.
  - Ghi chú của người dùng ở B1, B2 (nguyên văn ý): khóa dùng để so sánh dữ liệu ở database khác có phải là dữ liệu này không; nếu đúng mà tên, ID người dùng lập khác thì cảnh báo và đề xuất đổi đồng loạt, hoặc người dùng chấp nhận thì app vẫn nhận biết dữ liệu này; "nếu thực đúng thì chọn như đề xuất".
  - Bản sao tra cứu: C1 (a + b) mã ẩn, ID hiển thị, tên thiết bị, nhóm thiết bị, vị trí, bộ phận · C2 (a) cập nhật ngay khi thiết bị được thêm, sửa (kể cả từ đồng bộ Sheet) · C3 (a) database phụ không cập nhật được thì vẫn lưu ở Danh sách, đánh dấu chờ cập nhật, app tự thử lại · C4 (a) bản sao chỉ ở database có nhóm cần đến · C5 (a) Danh sách thiết bị luôn đúng, app tự sửa bản sao · C6 (a) tài khoản, bộ phận đọc thẳng database chính.
  - Đọc và hiển thị: D1 (a) hỏi song song, ghép trong app · D2 (a) lọc theo cột nhóm khác bằng bản sao · D3 (a) hiện phần có được, kèm dòng "Chưa tải được: <tên nhóm> · Thử lại" · D4 (a) chờ 20 giây · D5 (a) không xuất Excel, PDF khi thiếu, báo lỗi.
  - Ghi dữ liệu: E1 (a) ghi lần lượt, bước sau lỗi thì hoàn tác bước trước · E2 (a) nhật ký ghi ngay sau khi lưu ở database phụ · E3 (a) kế hoạch tự sinh bỏ qua lần đó, báo ở mục D.
  - Đồng bộ Sheet: F1 (a) đồng bộ từng nhóm riêng, lịch sử tra ID thiết bị qua bản sao · F2 (a) nhóm lỗi không chặn nhóm khác · F3 (a) quy tắc Sheet đã chốt (Chờ duyệt, không ghi đè, 1a 2b 3a) làm phần riêng sau phần 2.
  - Chuyển dữ liệu: G1 (b) bản sao tạo lại từ Danh sách thiết bị sau khi chuyển · G2 (a) trong lúc chuyển Danh sách thiết bị, lịch sử, phiếu vẫn ghi được · G3 (a) trong lúc chuyển Lịch sử hoặc Phiếu vẫn cho sửa thiết bị, bản sao ở đích cập nhật sau · G4 (a) người dùng tự chọn thứ tự chuyển ở mục D.
  - Giao diện: H1 (a) câu ngắn "Nhóm này chưa chuyển được sang database khác." · H2 (a) bỏ đoạn giải thích dài ở đầu mục D · H3 (a) không hiện bản sao ở mục D · H4 (a) cảnh báo "bản sao chờ cập nhật" ở dòng nhóm mục D.
  - Kiểm tra: I1 (a) chạy toàn bộ test 2 lần (chung một database và mỗi nhóm một database) · I2 (b) chạy liền 5 khung rồi báo một lần · I3 (a) test trên Postgres thử, người dùng thử trên Render.
  - Người dùng yêu cầu làm luôn, không hỏi lại (20/12/2026). Cách hiểu Claude tự chọn, chờ người dùng xem lại: (1) B1, B2 để trống ô Chọn → theo ghi chú "nếu thực đúng thì chọn như đề xuất" lấy (a). Khóa ngoại chỉ kiểm ID còn tồn tại, không so tên; phần "cảnh báo khi trùng mã mà tên khác, đề xuất đổi đồng loạt" là yêu cầu riêng, đã làm 25/12/2026 (`tool-ho-tro.md` mục 4, "Tên, ID khác nhau"). (2) B4: mặc định từ chối xóa và ghi tên database không trả lời; người dùng chọn "Thử lại" hoặc "Vẫn xóa" (hộp xác nhận). (3) A3 (b) cùng A4 (b): database phụ đã có nhóm thì không nhận nhóm khác.

> 🔒 **CHỐT Phần 2 database (bảng đánh giá 41 câu, 20/12/2026):** như danh sách trên · `docs/giao-dien/quan-tri.md`, nhánh `phan-2-database`

- **Code Phần 2 (nhánh `phan-2-code`, 20/12/2026, người dùng duyệt và cho merge 20/12/2026):** 5 khung đã viết; 4 nhóm Danh sách thiết bị, Lịch sử bảo trì, Lịch sử sửa chữa, Phiếu yêu cầu chuyển được ở mục D. Chi tiết kỹ thuật: `read.md` mục 9k. Chưa làm: F3 (phần riêng); hộp "Thử lại / Vẫn xóa" của B4 (app không có chỗ xóa hẳn thiết bị, chỉ ẩn). Cảnh báo trùng mã khác tên (ghi chú B1, B2) đã làm 25/12/2026.
- **Điểm tự chọn khi viết code (người dùng duyệt cả 15 điểm, 20/12/2026):**
  1. Bản sao tra cứu có thêm cột loại, mã tài sản, tần suất, mã thiết bị, ngày ngưng sử dụng, ngày ẩn (ngoài C1) vì Lịch sử, Kế hoạch, Phiếu cần các cột này để lọc và hiện.
  2. Database giữ cả Danh sách thiết bị và nhóm cần bản sao: bản sao là view (đọc thẳng Danh sách, không chép).
  3. C1 "bộ phận": Danh sách thiết bị không có cột bộ phận nên bản sao không có.
  4. A4: database phụ còn bản cũ chờ kiểm tra, hoặc đang nhận một nhóm, cũng tính là đã giữ một nhóm.
  5. B6: tài khoản đã xóa (xóa mềm) hiện "(đã xóa) tên"; dòng trỏ tới tài khoản không còn hiện "Tài khoản đã xóa". Chưa có câu thông báo riêng "tài khoản … đã bị xóa".
  6. B4: app không có đường xóa hẳn thiết bị, nên chưa có chỗ áp dụng.
  7. B8: kiểm dữ liệu lệch lúc máy chủ khởi động và sau mỗi lần chuyển; không kiểm định kỳ.
  8. H1: câu "Nhóm này chưa chuyển được sang database khác." dùng cho mọi nhóm có bảng mà chưa chuyển được.
  9. D3: dòng "Chưa tải được … · Thử lại" mới làm ở Lịch sử sửa chữa (trang duy nhất đọc 2 nhóm cùng lúc); trang khác lỗi thì báo lỗi như cũ.
  10. E2: dữ liệu đã lưu ở database của nhóm mà ghi nhật ký ở database chính lỗi thì dữ liệu vẫn giữ, người dùng thấy câu báo lỗi; nhật ký lần đó thiếu.
  11. Trong lúc chuyển Phiếu yêu cầu, lượt đồng bộ Sheet phiếu (nhập từ Sheet) báo nhóm đang chỉ xem và thử lại lượt sau.
  12. B7: bộ phận còn phiếu yêu cầu trỏ tới thì không xóa được (trước đây khóa ngoại chặn; nay app tự kiểm).
  13. Xóa một nguồn Google Sheet: dòng lịch sử đã nhập từ nguồn đó giữ mã nguồn cũ (không còn khóa ngoại để tự làm trống).
  14. E3: câu "… bị bỏ qua" áp dụng cho lượt tự đồng bộ Sheet (thiết bị, bảo trì, sửa chữa, phiếu); kế hoạch bảo trì tính khi xem nên không có lượt tự sinh để bỏ qua.
  15. Chuyển dữ liệu chép thêm extension `pg_trgm` và sequence mã phiếu sang database đích (cần để 2 nhóm này chuyển được, xem read.md L020).

> 🔒 **CHỐT code Phần 2 (20/12/2026):** 5 khung trên nhánh `phan-2-code` · `read.md` mục 9k · người dùng duyệt 15 điểm tự chọn và cho merge (20/12/2026)

**E. Cài đặt server:** các máy chủ app dùng để gửi, nhận; hiện có **Mail**, sau này thêm loại server khác vào mục này. Mail: trạng thái · Kiểm tra kết nối · Sửa cấu hình (mở cửa sổ `SuaCauHinhMail`) · 8 thông tin (máy chủ, cổng, bảo mật, tên đăng nhập, mật khẩu che, tiền tố tiêu đề, số ngày lấy mail lần quét đầu, chứng chỉ không hợp lệ) · dùng cho Quét mail phiếu BEO. Cấu hình mail **chuyển hẳn** khỏi ô Lịch tiệc (ô Lịch tiệc chỉ còn cập nhật mail mới, đã sửa bản vẽ).

- **Khung máy tính:** `NguonDuLieu_CaiDat_MacDinh` (mới mở, các mục thu gọn), `NguonDuLieu_CaiDatKhoa_Database` (mở đủ A–E), `NguonDuLieu_KhoaGoogle` (A, B), `_Them`, `_Dan`, `_Xoa`, `_Loi`; `NguonDuLieu_CaiDatKhoa_ThemDatabase`, `_ChuyenDuLieu`, `_DangChuyen`, `_ChuyenLoi`, `_ChuyenXong`, `_XoaBanCu`.
- **Khung điện thoại:** `MNguonDuLieu_CaiDat_MacDinh`, `MNguonDuLieu_CaiDatKhoa_Database` (đủ mục A–E), `MNguonDuLieu_KhoaGoogle`, `_Them`, `_Dan`, `_Xoa`, `_Loi`; hộp Database: `MNguonDuLieu_CaiDatKhoa_ThemDatabase`, `_ChuyenDuLieu`, `_DangChuyen` (chỉ có nút Đóng, không có ×), `_ChuyenLoi`, `_ChuyenXong`, `_XoaBanCu`.
- **Code hiện tại (kiểm 17/12/2026):** khóa chỉ đọc từ biến môi trường `GOOGLE_SA_KEY_JSON`, nếu không có thì `GOOGLE_SA_KEY_FILE` (`src/server/sheets.rs:48`); chỉ một khóa cho mọi ứng dụng. Database chỉ một, đọc `DATABASE_URL` (`src/server/db.rs:16`). Mail đọc 8 biến `MAIL_*` (`src/event_visual/server/mail.rs`). Chưa có tab Cài đặt. Nguồn Hồ sơ (`src/ho_so/settings.rs`) và MAINTENANCE REQUIRED (`src/sua_chua/settings.rs`) chưa có nút Tắt nguồn như bản vẽ ("⋯" Sửa / Tắt nguồn / Xóa nguồn).

#### Điện thoại

Nguồn dữ liệu là màn hình thao tác trên máy tính. **Không vẽ bản điện thoại**: trên điện thoại chỉ cần kéo ngang / cuộn và chọn nội dung trên bố cục máy tính. Riêng tab Cài đặt có bản điện thoại (xem trên).

### Cài đặt ứng dụng (`/settings?tab=apps`) — đã chốt

7 khung: `UngDung` (ô Bảo trì), `UngDung_SuaChua` (ô MAINTENANCE REQUIRED), `UngDung_LichTiec` (ô Lịch tiệc), `UngDung_HoSo` (ô Hồ sơ, ứng dụng đang tắt), `UngDung_NangLuong` (ô Năng Lượng: Tổng quan, 5 trang dữ liệu, Xuất file; thêm dòng "Nhập, sửa số liệu" 24/12/2026), `UngDung_NgoaiLe` (cửa sổ Ngoại lệ), `UngDung_XemThu` (Xem thử như… + chọn bộ phận).

- **Tiêu đề "Cài đặt ứng dụng"**, cùng hàng có "Xem thử như…". Tên mục trên menu Quản trị cũng đổi thành "Cài đặt ứng dụng".
- **5 ô theo 5 ứng dụng chính:** Bảo trì · MAINTENANCE REQUIRED · Lịch tiệc · Hồ sơ · Năng Lượng, mỗi ô ghi "Đang bật / Đang tắt" sau tên.
- **Hàng ứng dụng:** tên · Được dùng ☑ Người quản trị ☑ Người theo dõi · Bộ phận · công tắc bật/tắt cả ứng dụng. **Không có ô "Admin"**: Admin mặc định dùng và xem được hết. Ứng dụng tắt thì các dòng tính năng mờ đi. **QT13 (đã chốt):** ứng dụng tắt thì người khác không thấy; Admin vẫn thấy trên menu với nhãn "Đang tắt".
- **MAINTENANCE REQUIRED — quyền tách riêng (QT14):** Tạo yêu cầu · Chi tiết · Nhận sửa · 7 dòng "Kết quả: …" (Hoạt động bình thường, Đang theo dõi, Chờ nhà thầu phản hồi, Thiếu vật tư, Cần bổ sung thông tin, Không nhận phiếu này, Đề xuất hủy) · Duyệt hủy thiết bị (Chỉ Admin). Cột Người theo dõi của 7 dòng Kết quả có ô tick: tick thì Người theo dõi **được giao phiếu** ghi được kết quả đó, kết quả luôn chờ Admin / Người quản trị duyệt. Khi tách quyền gộp cũ "Xử lý yêu cầu sửa chữa", mỗi dòng mới chép đúng vai trò, bộ phận, ngoại lệ của quyền cũ.
- **Người chưa có bộ phận** không dùng được tính năng có giới hạn bộ phận; Admin vẫn dùng được hết (QT15). Code hiện cho người chưa có bộ phận lọt qua giới hạn này.
- **Bảng tính năng:** Tính năng · Người quản trị · Người theo dõi · Bộ phận · Ngoại lệ N · Bật. Vai trò không được phép hiện "—". Tính năng chỉ Admin hiện chữ "Chỉ Admin", không có ô chọn.
- **Đủ trang và form phụ:** trang chính in đậm, form phụ thụt vào có "└" ngay dưới trang chứa nó:
  - Bảo trì: Tổng quan · Danh sách thiết bị (└ Thêm thiết bị, Chi tiết thiết bị, Sửa thiết bị, Ẩn thiết bị) · Kế hoạch năm · Lịch bảo trì tháng · Lịch sử bảo trì (└ Thêm lần bảo trì, Xóa lần bảo trì) · Lịch sử sửa chữa (└ Sửa chữa thiết bị) · Xuất file (CSV/Excel) · Đồng bộ Google Sheet (chỉ Admin).
  - Dưới bảng Bảo trì có ô **"Bộ phận người hỗ trợ (form Bảo trì thiết bị)"** (người dùng 23/12/2026): mặc định bộ phận kỹ thuật, chọn được bộ phận khác.
  - MAINTENANCE REQUIRED: Tổng quan · MAINTENANCE REQUIRED (└ Tạo yêu cầu sửa chữa, Chi tiết yêu cầu sửa chữa, Nhận sửa, 7 dòng Kết quả: Hoạt động bình thường / Đang theo dõi / Chờ nhà thầu phản hồi / Thiếu vật tư / Cần bổ sung thông tin / Không nhận phiếu này / Đề xuất hủy, Duyệt hủy thiết bị (chỉ Admin)) · Xuất file (CSV/Excel).
  - Lịch tiệc: Tổng quan · Lịch tuần · Lịch tháng (└ Chi tiết tiệc, Xem phiếu BEO / layout, Tải phiếu BEO / layout (người dùng 23/12/2026), Mô phỏng sân khấu, Khớp BEO và Chọn phiếu BEO (chỉ Admin)) · Check thiết bị (└ Nhập thông số tiêu chuẩn) · Xuất file (CSV/Excel). Đã bỏ "Xuất PDF" (A6).
  - Hồ sơ: Tổng quan · Danh sách hồ sơ (└ Chi tiết hồ sơ, Thêm file / hồ sơ: Gia hạn, Thêm file / hồ sơ: Hạng mục mới) · Hướng dẫn vận hành (└ Thêm hướng dẫn, E2) · Xuất file (CSV/Excel).
  - Năng Lượng: Tổng quan · Điện · Nước thủy cục · Điện W Cafe · Nước thải · Chỉ số điện tòa nhà · Xuất file (CSV/Excel).
- **Quyền Xuất file (E1, đã chốt):** mỗi ứng dụng (mỗi thẻ) có **một dòng quyền "Xuất file (CSV/Excel)" chung** cho mọi trang của ứng dụng đó. Quyền xuất đi kèm quyền xem: trang nào người dùng không được xem thì không hiện nút xuất ở trang đó. Nút **Xuất (Excel · CSV)** có ở mọi trang danh sách / dữ liệu (đã vẽ 16/12/2026): Bảo trì (5 trang), danh sách MAINTENANCE REQUIRED, Lịch tiệc tháng, Lịch tiệc tuần, Check thiết bị, Danh sách hồ sơ, 5 trang dữ liệu Năng Lượng; cả bản điện thoại. Trang Tổng quan, cửa sổ và form không có nút Xuất.
- **Quét mail không nằm ở đây:** thuộc Nguồn dữ liệu (ô Lịch tiệc), không hiện cho tài khoản nào khác. Code đang có ứng dụng riêng "Quét mail" (`mail.scan`, `mail.refresh`): bỏ ứng dụng này khỏi danh sách ứng dụng và khỏi trang Tất cả ứng dụng; quét mail chỉ Admin dùng, ở Nguồn dữ liệu.
- **Ngoại lệ:** cửa sổ Luôn hiện / Luôn ẩn cho từng người, bắt buộc ghi lý do (giống `settings_scope.rs`).
  - Ngoại lệ "Luôn hiện" không vượt mức quyền tối thiểu trong code.
  - **"Thêm lần bảo trì" mở cho Người theo dõi (người dùng yêu cầu 20/12/2026, nhắc lại 23/12/2026):** cột Người theo dõi có ô tick, mặc định đã tick. Cấm một người: Ngoại lệ → Luôn ẩn. Giới hạn bộ phận: ô Bộ phận ở dòng đó. "Xóa lần bảo trì" vẫn chỉ Người quản trị trở lên.
  - **Người theo dõi thêm và sửa (người dùng yêu cầu 26/12/2026):** "chỉ được sửa đúng nội dung mình nhập", "từ khi nhập xong đến 24h hôm sau", "các quyền thêm, sửa nội dung mặc định cho người theo dõi có thể thao tác (tuy nhiên cần có nút tích quyền khóa không cho)". Các dòng có ô tick, mặc định đã tick: Thêm thiết bị, Sửa thiết bị, Thêm / Sửa lần bảo trì, Sửa chữa thiết bị, Sửa lần sửa chữa, Thêm vật tư, Nhập / Xuất / Chuyển kho, Nhập số kiểm kê, Sửa lần nhập xuất kiểm kê, Nhập, sửa số liệu (Năng Lượng), Hạng mục mới (Hồ sơ), Thêm hướng dẫn. Người quản trị trở lên không bị giới hạn ngày và người nhập. Hạn sửa ở `src/server/han_sua.rs`, tính theo lúc nhập, giờ Việt Nam.
  - Giữ từ Người quản trị trở lên: mọi nút Xóa, Ẩn thiết bị, Gia hạn hồ sơ, thêm file vào hướng dẫn có sẵn, sửa vật tư của người khác.
  - Sửa lần bảo trì đã có trên Google Sheet: app đổi ngay, Google Sheet chờ Admin duyệt như các thay đổi khác. Lần sửa chữa đọc từ Google Sheet và phiếu MAINTENANCE REQUIRED không sửa ở Lịch sử sửa chữa.
  - Hộp chọn Bộ phận mở lên trên khi bên dưới nút không đủ chỗ (dòng cuối bảng).

> 🔒 **CHỐT mở "Thêm lần bảo trì" cho Người theo dõi (23/12/2026), thay cách c của L019:** · `src/apps.rs`, `src/api/history.rs`, `migrations/0046_mo_them_bao_tri_nguoi_theo_doi.sql`, nhánh `luu-nhanh`

- **Xem và tải phiếu BEO (người dùng 23/12/2026):** "người theo dõi cũng có quyền xem và tải, nhưng cũng có nút cấm người nào xem hoặc tải". Hai dòng riêng "Xem phiếu BEO / layout" và "Tải phiếu BEO / layout", mặc định Người theo dõi được cả hai. Cấm một người: nút **Ngoại lệ** ở dòng đó → chọn người → **Luôn ẩn** → lý do. Cấm xem thì cũng không tải được; cấm tải thì vẫn xem được. Giới hạn: xem trong app thì file vẫn phải gửi về trình duyệt, nên cấm tải là bỏ nút và chặn đường tải, không ngăn được chụp màn hình hoặc người rành kỹ thuật lấy file.
- **Xem thử như…:** chọn một người, hiện danh sách tính năng người đó dùng được theo từng ứng dụng.
- **Xem như người này (người dùng yêu cầu 23/12/2026):** "nó phải giống tài khoản thật thì anh mới biết tài khoản đó hiện gì. hiện như thế nào". Nút ở khung Xem thử mở cả app đúng như người đó thấy: menu, trang, nút, dữ liệu. Mọi trang có thanh "Đang xem thử: <tên> · <vai trò>" và nút **Thoát**. Chỉ xem: máy chủ chặn mọi thao tác ghi, gửi ảnh, xuất file. · `src/server/auth/xem_thu.rs`, `src/components/xem_thu.rs`, `migrations/0055_xem_thu.sql`
  - Điểm tự chọn, chờ người dùng xem: có một dòng trong Nhật ký thay đổi mỗi lần bắt đầu xem thử; nút của người đó vẫn hiện, bấm lưu thì báo "Đang xem thử: chỉ xem, không lưu."; tài khoản còn mật khẩu tạm thì xem thử bỏ qua trang đổi mật khẩu; Admin thường không xem thử được admin gốc; xem thử giữ tới khi bấm Thoát hoặc Đăng xuất; thông báo tính năng mới của người đó không hiện khi xem thử (hiện mà không ghi đã xem thì lặp lại ở mỗi trang).

Khi viết code (cần hỏi kỹ từng phần):
> 🔒 **CHỐT code Cài đặt ứng dụng tách quyền theo form phụ + quyền Xuất file (23/12/2026):** đủ dòng như trên cho MAINTENANCE REQUIRED, Lịch tiệc, Hồ sơ; chép quyền cũ sang dòng mới (chỉ thêm, không xóa); Xuất Excel · CSV ở Lịch tiệc tháng, tuần, Danh sách hồ sơ; máy chủ kiểm cả quyền xuất và quyền xem trang; bỏ Quét mail khỏi trang Tất cả ứng dụng · `src/apps.rs`, `cai_dat_ung_dung/thu_tu.rs`, `migrations/0041_tach_quyen_tiec_ho_so.sql`, `event_visual/server/xuat_file.rs`, `ho_so/server/xuat_file.rs`, nhánh `quyen-form-phu`

**Điểm tự chọn (chờ duyệt):**
1. Tên dòng "CHECKS-CC-DC" theo tên đang dùng trên menu (bản vẽ ghi "Check thiết bị").
2. "Nhập thông số tiêu chuẩn" cho cả Người theo dõi (bản vẽ để "—"), vì quy tắc 9a cho trưởng bộ phận và người được chọn sửa dù vai trò nào. Dòng này gồm mọi mục ở tab Cài đặt của CHECKS-CC-DC. Tắt thì chỉ xem.
3. Nút "Tải file ⬇" đặt trên thanh của trình xem phiếu BEO / layout, bên phải tên file.
4. 🔒 **CHỐT 26/12/2026:** Chi tiết hồ sơ và Hướng dẫn vận hành: ai xem được là tải được, không có dòng cấm tải riêng.
5. Thẻ Trang chủ đi theo quyền Tổng quan của ứng dụng; ô "Cần xử lý hôm nay" đi theo quyền xem danh sách (Lịch tiệc: Lịch tháng).
6. CHECKS-CC-DC giữ Excel · PDF, không thêm CSV. Người theo quyền Xuất file mới thấy hai nút này.
7. Bấm tên ứng dụng trên menu mà trang mặc định bị cấm thì mở trang đầu tiên còn được dùng.
- Tên tự đặt cần xác nhận lại khi viết code: "Duyệt hủy thiết bị", "Nhập thông số tiêu chuẩn". ("Xác nhận thông tin, nhận sửa" đã đổi thành "Nhận sửa", A5.)

### Tài khoản của tôi (`/settings?tab=account`) — đã chốt

2 khung: `TaiKhoan` (bình thường), `TaiKhoan_DoiMatKhau` (đang đổi mật khẩu).

- **Thẻ tài khoản:** ảnh chữ cái đầu tên · họ tên · @tên đăng nhập · Vai trò (nhãn) · Bộ phận (★ Trưởng bộ phận nếu có) · "Bộ phận của tôi ▸" · nút "Đổi mật khẩu".
- **Thứ tự thẻ** (người dùng yêu cầu 23/12/2026): danh sách các thẻ với nút ▲ ▼, Lưu (chỉ sáng khi có thay đổi), Về mặc định. Chỉ hiện ứng dụng người đó dùng được. Cột `users.thu_tu_the` (`0042`).
- **Đổi mật khẩu mở ngay trong thẻ** (code đang chuyển sang trang riêng `/change-password`): Mật khẩu hiện tại · Mật khẩu mới · Nhập lại mật khẩu mới · báo lỗi (ví dụ "Mật khẩu xác nhận không khớp.") · Hủy / Lưu mật khẩu mới.
- **Nút hiện mật khẩu (con mắt) ở cuối từng ô**, bật/tắt riêng từng ô để người dùng kiểm tra gõ sai ở đâu.
- **Bỏ chữ giải thích:** bỏ dòng "Quên mật khẩu hoặc cần đổi vai trò? Liên hệ quản trị viên." và dòng quy tắc mật khẩu; quy tắc chỉ hiện dưới dạng báo lỗi khi nhập sai.

Khi viết code (cần hỏi kỹ):
- **Hạn đăng nhập** (người dùng đồng ý 26/12/2026): 7 ngày tính từ **lần dùng gần nhất**, không phải từ lúc đăng nhập. Mở trang, bấm nút đều tính là dùng; trang để mở tự hỏi số thông báo thì không tính. Code: `session::gia_han`, `middleware::require_login`.
- Trang `/change-password` vẫn cần cho người đang dùng mật khẩu tạm (bắt buộc đổi khi đăng nhập) — giữ trang đó hay dùng chung form này.
- Đã chốt: tài khoản thường mở thẻ này trong Quản trị, menu Quản trị chỉ còn "Tài khoản của tôi".

### Các cửa sổ (máy tính) — đã chốt

Mỗi khung là trang nền + cửa sổ. Bỏ chữ giải thích dài; chỉ giữ một dòng ngắn ở cửa sổ không làm lại được.

- **Người dùng:** `NguoiDung_Them` (Tên đăng nhập · Họ tên · Vai trò · Bộ phận · báo lỗi · Hủy / Tạo tài khoản — ô Bộ phận là phần mới so với code), `NguoiDung_MatKhauTam` (mật khẩu tạm + Sao chép · "Chỉ hiện một lần. Chép lại trước khi đóng." · Tôi đã ghi lại), `NguoiDung_Sua` (Tên đăng nhập chỉ xem · Họ tên · Vai trò · Bộ phận · ☑ Trưởng bộ phận), `NguoiDung_DatLai`, `NguoiDung_Khoa` (nút đỏ), `NguoiDung_Xoa` (gõ lại tên đăng nhập, nút đỏ "Xóa vĩnh viễn").
- **Bộ phận:** `BoPhan_Them`, `BoPhan_Sua` (Tên bộ phận · Mã ngắn · Mô tả · Màu bằng chấm màu), `BoPhan_Ngung` (nút đỏ).

### Điện thoại — đã chốt

17 khung, bảng đổi thành thẻ, lọc 2 cột không nhãn, thanh dưới "QUẢN TRỊ" + các mục con:
`MTaiKhoan`, `MTaiKhoan_DoiMatKhau`, `MTaiKhoan_NguoiThuong`, `MNguoiDung`, `MBoPhan`, `MNhatKyThayDoi`, `MUngDung` (mỗi tính năng là một khối: tên + công tắc, vai trò, bộ phận, ngoại lệ), `MUngDung_NangLuong` (ô Năng Lượng), và 9 cửa sổ mở toàn màn hình: `MNguoiDung_Them / _MatKhauTam / _Sua / _DatLai / _Khoa / _Xoa`, `MBoPhan_Them / _Sua / _Ngung`. Nguồn dữ liệu không có bản điện thoại, trừ tab Cài đặt (xem trên).

## 3. Chưa vẽ

Cập nhật 16/12/2026 (F10):
- **Đã vẽ đủ** các màn hình Quản trị trên máy tính, gồm ô Năng Lượng của Cài đặt ứng dụng (A8) và Nguồn dữ liệu, Chờ duyệt ghi Sheet, cài đặt ô "Cần xử lý hôm nay" (G1, xem `tong-quan.md`).
- Bản điện thoại ô Năng Lượng của Cài đặt ứng dụng: đã vẽ và chốt (`MUngDung_NangLuong`, kiểu như `MUngDung`: 7 khối Tổng quan, 5 trang dữ liệu, Xuất file). Nguồn dữ liệu không vẽ bản điện thoại (đã chốt). Hiện không còn màn hình Quản trị nào chưa vẽ.
- ~~Chưa làm code: Dữ liệu chung, ô Nguồn dữ liệu, tab Cài đặt.~~ Đã có code (đối chiếu 24/12/2026).

## Bong bóng thông báo (23/12/2026)

> 🔒 **CHỐT ý (23/12/2026):** "khi có thay đổi thì hiện bong bóng thông báo cho từng thẻ và từng tài khoản được chỉ định"; "bong bóng làm song song" · `src/api/bong_bong.rs`, `src/server/bong_bong.rs`, `src/components/bong_bong.rs`, `cai_dat_ung_dung/nguoi_nhan.rs`, migration 0048

> 🔒 **CHỐT (24/12/2026):** "luôn tạo bong bóng thông báo. áp dụng cho 2 app". Làm tính năng mới thì làm luôn hai việc: dữ liệu mới sinh ra phải được đếm ở `bong_bong` của ứng dụng đó, và thêm một dòng vào `bong_bong_tin` trong migration để báo tính năng mới (chỉ gắn được vào ứng dụng có thẻ).

- Số đỏ ở thẻ Trang chủ và menu (máy tính, điện thoại); điện thoại có chấm đỏ trên nút mở menu. Trên 99 ghi "99+".
- Admin chọn người nhận: Cài đặt › Cài đặt ứng dụng › từng ứng dụng › **Thông báo**. Chưa chọn thì không ai nhận. Người không có quyền xem ứng dụng thì không có số.
- **Điểm tự chọn (chờ duyệt):**
  - Đếm: Bảo trì = lần bảo trì mới (nhập tay và từ Google Sheet) + số thiết bị được thêm, sửa, ẩn, đổi ảnh (24/12/2026); tính năng mới của ứng dụng cũng đếm, mở ứng dụng thì hiện câu báo một lần; MAINTENANCE REQUIRED = số phiếu mới hoặc đổi trạng thái mà người đó được xem, không đếm ảnh và ghi chú; Lịch tiệc = phiếu BEO mới hoặc bản sửa của tiệc từ hôm nay; Hồ sơ = file, hạng mục mới; Năng Lượng = nguồn bắt đầu đồng bộ lỗi.
  - Mở ứng dụng là hết số của ứng dụng đó. Việc do chính mình làm không đếm (Lịch tiệc và Năng Lượng không ghi ai làm nên ai cũng thấy).
  - Người mới được chọn đếm từ lúc được chọn.
  - Số cập nhật khi chuyển trang hoặc quay lại tab, không tự nhảy khi để yên.
- **Chưa có:** dòng lịch tiệc đổi trong Google Sheet (mỗi lần đồng bộ ghi lại cả bảng nên không biết dòng nào mới), hồ sơ sắp hết hạn (đã có ở "Cần xử lý hôm nay").

## Cài đặt mới (25/12/2026)

> 🔒 **CHỐT (người dùng đồng ý 25/12/2026):** Cài đặt còn 4 mục.

1. **Tài khoản của tôi**: một trang liền, **không có tab con** (người dùng sửa 25/12/2026): thông tin của mình, rồi Người dùng, Bộ phận (Admin) hoặc người trong bộ phận (trưởng bộ phận). Thêm tài khoản phải chọn bộ phận: bộ phận có sẵn, tạo mới ngay trong cửa sổ, hoặc "Không cần bộ phận".
2. **Nhật ký hoạt động**: đăng nhập, đăng xuất, sai mật khẩu, thao tác, tải file; xóa theo khoảng ngày; tự xóa sau 12 tháng (chỉnh được); luôn giữ dòng ghi ai đã xóa.
3. **Cài đặt dữ liệu** (tên cũ Nguồn dữ liệu): nút "+ Thêm thẻ" ở đầu trang, danh sách các thẻ cũ và mới như nhau. Thẻ tự tạo ngang hàng Bảo trì, Năng Lượng: có ở Trang chủ, menu chính, có trang con, phân quyền, đổi tên, đổi màu. Chỉ Admin thêm, sửa thẻ. Ảnh, file: chọn nơi lưu theo từng thẻ. Xóa thẻ, dòng, ảnh, file, hoặc bỏ ô đang có dữ liệu: hộp xác nhận ghi rõ sắp xóa bao nhiêu, đồng ý là **xóa thật**, không có ẩn hay khôi phục (người dùng 25/12/2026: "xóa mà dc xác nhận là xóa thật chứ ẩn gì"; thay điều chốt cũ "xóa = ẩn"). Tab "Cài đặt" bên trong đổi tên "Kết nối".
4. **Cài đặt giao diện** (tên cũ Cài đặt ứng dụng): tên app, logo, màu chung, màu và tên từng thẻ, bật/tắt theo từng người. Đổi tên thẻ thì các chỗ liên quan đổi theo; tab Google Sheet và thư mục Drive giữ tên. Màn hình là một trang liền: Chung, Các thẻ (thứ tự chung, tên, màu, tên mục con, bật), Giao diện theo mùa, "Quyền dùng từng thẻ, từng người" (thu gọn khi mở). Điểm tự chọn: không chia 4 tab nhỏ như bản vẽ 5; bấm Lưu mới đổi; đổi tên thẻ thì hỏi lại; logo thu về PNG 256 px; người đã tự xếp thứ tự thẻ thì giữ thứ tự của mình.
   - **Biểu tượng trên điện thoại** (người dùng 31/12/2026: "Tôi muốn nó đổi được như đổi logo trong app"): cạnh Logo, có ảnh xem trước bo góc, Đổi biểu tượng, Bỏ biểu tượng. Chỉ Admin. Lưu ở database (`giao_dien.bieu_tuong`), app trả ở `/bieu-tuong`. Điểm tự chọn: chưa đặt riêng thì dùng logo, chưa có logo thì dùng hình có sẵn nền xanh; ảnh không vuông thì thêm nền trắng cho vuông, không cắt; ảnh này cũng là biểu tượng trên tab trình duyệt. Điện thoại đã lưu app từ trước giữ ảnh cũ: xóa biểu tượng rồi thêm lại.

**Yêu cầu cho Thêm thẻ:** "việc hướng dẫn và gợi ý phải ghi rõ": gợi ý sẵn bảng dữ liệu; gợi ý nơi lưu (Google Sheet, Excel, database) và cách lưu; gợi ý phép tính; lấy số liệu từ nhiều trang. Bản vẽ 4 bước có gợi ý (theo dõi gì, các ô, nơi lưu, tính toán): **người dùng duyệt 25/12/2026**. Gợi ý lấy từ mẫu và quy tắc viết sẵn.

> 🔒 **CHỐT (người dùng đồng ý 26/12/2026 sau khi xem ảnh):** Thêm thẻ và các điểm tự chọn dưới đây · `src/the_moi/`, commit `fba6976`.

- 6 bước: Theo dõi gì, Các ô, Nơi lưu, Tính toán, File và ảnh, Trang chủ và quyền. Bước nào cũng có "Hướng dẫn bước này". Code: `src/the_moi/cai_dat/`.
- Nơi lưu: trong app; trong app và ghi thêm dòng vào cuối Google Sheet (không thêm cột, không sửa dòng cũ); chỉ đọc từ Google Sheet. File Excel, CSV đưa vào một lần, nhiều file và nhiều tab cùng lúc được.
- Điểm tự chọn:
  1. Ô "Gọi mỗi dòng là" để đặt tên menu và nút.
  2. Bảng "Gần đây" ở Tổng quan mở sẵn; bảng ở trang Danh sách thu gọn.
  3. Màu nhãn tình trạng đoán theo chữ (Xong: xanh, Chưa xong: cam).
  4. Số lấy từ thẻ khác tính theo tháng, chưa ghép theo từng người.
  5. Ghi Sheet lỗi thì thử lại sau 5 phút.
  6. File tối đa 10 MB.
  7. Bản nháp chỉ lưu trên máy đang dùng.
  8. Xóa thẻ, xóa dòng trong app không đụng Google Sheet.
  9. ~~Dữ liệu luôn lưu ở database chính.~~ Bỏ 27/12/2026, xem dưới.

**Thẻ tự tạo và Vật tư có ô cài đặt như Bảo trì, Năng Lượng** (người dùng 27/12/2026: "thêm thẻ nhưng lại không cho thêm database. điều này là không hợp lý. thẻ vật tư cũng không có chỗ chọn nguồn... yêu cầu của tôi là các tính năng phải giống các thẻ đang làm. tức là có thể tự sinh ra các tab cài đặt giống như thẻ bảo trì, năng lượng"):

- Mỗi thẻ thêm xong tự có: một nút có chấm màu cùng hàng với Bảo trì, Năng Lượng; danh sách nguồn Google Sheet (+ Thêm nguồn, trạng thái, tự đồng bộ, lần gần nhất, Kiểm tra kết nối, Kiểm tra dữ liệu, Đồng bộ); một dòng chọn khóa ở Kết nối › B; một dòng ở Kết nối › D để chọn, chuyển database. Vật tư cũng vậy.
- Bước 3 của Thêm thẻ: admin gốc chọn Database chính hoặc một database phụ còn trống. Quy định "mỗi database phụ chỉ giữ một nhóm" (20/12/2026) giữ nguyên.
- Điểm tự chọn, người dùng đồng ý 27/12/2026:
  1. Dòng lấy từ Sheet chỉ sửa trên Sheet; dòng nhập trong app không bị đồng bộ đụng tới.
  2. Vật tư: đồng bộ chỉ điền ô còn trống của vật tư, không đè, không xóa vật tư. Lượt nhập, xuất, kiểm kê theo đúng Sheet.
  3. Lần đồng bộ làm mất hơn một nửa số dòng của nguồn (từ 20 dòng) thì dừng, chờ bấm xác nhận.
  4. Xóa nguồn thì dữ liệu đã đọc ở lại trong app và sửa được.
  5. Thẻ mới dùng khóa Google của Dữ liệu chung cho tới khi chọn khóa khác.

## Thẻ Vật tư

Xem `docs/giao-dien/vat-tu.md`.

## Ghép cột của nguồn Google Sheet (28/12/2026)

> Người dùng: "VIỆC THÊM NGUỒN LÀ CÓ KIỂM TRA VÀ CHỌN CỘT HIỂN THỊ NỘI DUNG. KHÔNG ÉP CỨNG BẤT KỲ 1 FILE NỘI DUNG NÀO Ở TRONG CODE".

- Thêm nguồn: dán link, bấm Xem các tab, tick tab. Mỗi tab có bảng Ghép cột: nội dung trong app, cột trong file, dữ liệu mẫu. Đủ cột có dấu * mới bấm Thêm được.
- App điền sẵn cột trùng tên; cột tên gần giống thì điền kèm nhãn "đoán" để xem lại.
- Sửa nguồn: cùng bảng đó, nút Đọc lại cột.
- Cột đã chọn bị đổi tên hoặc mất: lượt đồng bộ dừng, không ghi gì, báo tên nội dung cần chọn lại.
- Áp dụng: Danh sách thiết bị, Lịch sử bảo trì, Lịch sử sửa chữa, 4 file Năng Lượng, Vật tư, thẻ tự tạo, Lịch Banquet. Dữ liệu chung có bước ghép cột riêng từ trước.
- Danh sách thiết bị: chỉ ID và Tên là bắt buộc. File không có cột nhóm thì thiết bị mới vào nhóm "Chưa phân nhóm" (điểm tự chọn), thiết bị cũ giữ nhóm đang có.
- File không bị sửa tiêu đề.
- Năng Lượng: cột tính toán không có trong file thì chọn "Tính trên app" hoặc "Bỏ qua, không tính"; xem `nang-luong.md`.
- Nhãn bộ lọc và đầu cột ghi theo tên cột đã ghép (28/12/2026: "ví dụ file tôi ghi là bộ phận. thì bộ lọc cũng phải ghi là bộ phận"). File dùng đúng tên của app thì giữ nhãn cũ. Nhiều file đặt tên khác nhau thì ghi "Bộ phận / Tổ" (điểm tự chọn).
- Hồ sơ kỹ thuật có cùng bảng Ghép cột, ở khung cài đặt riêng (`ho-so.md`).

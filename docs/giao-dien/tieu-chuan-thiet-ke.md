# Tiêu chuẩn thiết kế — áp dụng cho MỌI trang, mọi ứng dụng, kể cả ứng dụng làm sau này

> Đọc file này TRƯỚC khi vẽ hoặc viết giao diện. Quy tắc riêng của từng ứng dụng nằm ở `docs/giao-dien/<ứng dụng>.md`; khác nhau thì phần người dùng chốt riêng cho trang đó được ưu tiên.
> Người dùng yêu cầu lập file này ngày 23/12/2026: "Ghi vào tiêu chuẩn thiết kế các nội dung này".

## 1. Màu theo nội dung

> 🔒 **CHỐT tô màu thống nhất (23/12/2026):** "tất cả các thẻ trang chủ, trang tổng quan đều phải tô màu và thống nhất như vậy … phải làm ngay từ đầu" · `style/tailwind.css` (`.mau-*`), `src/components/ui/card_frame.rs`, `stat_tile.rs`, `section_card.rs`, `tong_quan.rs`

> 🔒 **CHỐT màu theo nội dung (23/12/2026):** người dùng chê bản tô mỗi trang một màu ("tô màu mà không xem nội dung bên trong"), xem ảnh bản màu theo nội dung và chốt "sau này phải thế nhé" · `src/components/ui/mau.rs`, `.sac-*` trong `style/tailwind.css`

Một kiểu chung:
- **Ô số và khối có màu theo NỘI DUNG**, cùng nội dung thì cùng màu ở mọi ứng dụng. Bảng tra duy nhất: `src/components/ui/mau.rs` (`mau_theo_ten`).
- Dải tên thẻ ở Trang chủ, số tổng (Tổng số hồ sơ, Thiết bị đang quản lý…) và khối chung dùng màu của ứng dụng.
- **Tên mục ở trên, số ở dưới**; tên mục cỡ 14px, không dùng chữ mờ. Thân bảng và biểu đồ nền trắng.

| Màu | Nội dung |
|---|---|
| Đỏ | Trễ hạn, Hết hạn |
| Vàng | Sắp đến hạn, Sắp hết hạn, Cần gia hạn, Cần kiểm tra…, Chờ xử lý, Mới báo |
| Xanh lá | Đã hoàn thành, Còn hiệu lực, Đã đóng |
| Xanh dương | Kế hoạch, Đang sửa, Sắp tới, 7 ngày tới |
| Tím | Đang chờ duyệt |
| Cam | Hôm nay |
| Xám | Đã diễn ra |
| Năng Lượng | Điện vàng, Nước xanh dương, Nước thải xám, W Cafe nâu |

Khi thêm ứng dụng mới:
1. `style/tailwind.css`: thêm một dòng `.mau-<key>` (key lấy ở `src/apps.rs`, `APPS`), màu khác các ứng dụng đã có. Ứng dụng có tính năng `<key>.overview` mà thiếu dòng này thì bài kiểm tra `moi_ung_dung_deu_co_mau` báo lỗi.
2. Thẻ Trang chủ: dùng `CardFrame app="<key>"` + `CardStats`; không tự vẽ khung riêng.
3. Trang Tổng quan: dùng `overview_page("<key>", …)` + `StatGrid`/`StatTile` + `SectionCard`/`OverviewList`; các khung này tự lấy màu. Ô cần nội dung riêng (như Năng Lượng) thì dùng `APP_FRAME` và `APP_STRIP`.
4. Tên mục mới có nghĩa riêng thì thêm một dòng vào bảng màu ở `src/components/ui/mau.rs`, chọn màu đúng nghĩa theo bảng trên; không để cả trang một màu.
5. Bảng và biểu đồ dài có nút Ẩn ▴ / Hiện ▾, mở trang thì thu gọn.

## 2. Hiệu ứng nổi khối (3D)

> 🔒 **CHỐT hiệu ứng nổi khối toàn app (23/12/2026):** "Tôi nghĩ hiệu ứng 3d áp dụng cho toàn app. Thống nhất như vậy đi" · `style/tailwind.css` (`.the-noi`, `.noi-3d`, `.thanh-3d`, lớp base cho nút và dòng bảng), `public/event-visual.css` (Lịch tuần)

| Phần | Khi lê chuột vào | Cách làm |
|---|---|---|
| Thẻ nhỏ: thẻ Trang chủ, ô số, thẻ phiếu, thẻ tiệc, thẻ trên điện thoại | Nổi lên, đổ bóng | thêm lớp `the-noi` |
| Dòng trong bảng | Nổi lên, đổ bóng | có sẵn (`tbody tr`) |
| Nút, link dạng nút, mục menu trái | Nổi nhẹ; bấm thì lún xuống | có sẵn |
| Dòng, ô, cột trong biểu đồ | Nổi lên, phóng to nhẹ | lớp `noi-3d`; thanh, cột thêm `thanh-3d` |
| Khung lớn chứa bảng hoặc biểu đồ | Đứng yên, chỉ có bóng | có sẵn |

- Điện thoại không có chuột: thẻ, dòng biểu đồ và nút phản hồi khi chạm.
- Máy đặt "giảm chuyển động" thì không di chuyển.
- Thẻ và dòng bảng nhích bằng `top`. **Không** dùng `transform` / `translate` / `filter`, **không** đặt `z-index` cho chúng: menu "⋯" và hộp thoại `position: fixed` nằm bên trong sẽ sai chỗ hoặc bị che.

## 3. Biểu đồ: tô màu phân loại

> Người dùng yêu cầu (23/12/2026): "lê chuột vào thì hiện nổi lên. tô màu phân loại từng ngày" · `src/components/ui/muc_so.rs`

- Mỗi ngày một màu theo mức, luôn có dòng chú thích màu ở trên biểu đồ. Dùng chung `Muc` và `chu_thich_muc`, không tự chọn màu ở từng trang.
- Năng Lượng: dưới trung bình của kỳ xanh lá · từ trung bình vàng · từ 1,5 lần trung bình đỏ.
- Tiệc theo ngày: 1–2 tiệc xanh lá · 3–4 vàng · từ 5 đỏ (cùng mức với Lịch tháng).
- Biểu đồ đã có màu theo nghĩa (Đã hoàn thành, Sắp đến hạn, Trễ hạn) thì giữ màu đó.

## 4. Theo cỡ màn hình

> 🔒 **CHỐT theo cỡ màn hình và màu biểu đồ theo mức (23/12/2026):** người dùng xem ảnh, "ok. chốt" · nhánh `man-hinh`

> Người dùng đồng ý 3 điểm (23/12/2026): Tổng quan giãn hết bề ngang, màn hình lớn chữ to dần, máy tính bảng dọc dùng menu dưới · `style/tailwind.css`, `src/components/app_header.rs`

| Bề ngang | Menu | Nội dung |
|---|---|---|
| Dưới 768 px (điện thoại) | thanh dưới | kiểu điện thoại |
| 768–1023 px (máy tính bảng dọc) | thanh dưới | kiểu máy tính |
| Từ 1024 px | menu trái | kiểu máy tính |
| Từ 1600 px | menu trái | chữ, ô, nút to dần: 1920 = 18 px, 2560 = 22 px, tối đa 26 px |

- **Kích thước viết bằng rem, không viết px** (13px = `0.8125rem`): px không to theo màn hình. Test `co_chu_viet_bang_rem` chặn cỡ chữ px.
- Trang chủ và trang Tổng quan giãn hết bề ngang (`.tong-quan-rong`). Khối xếp tối đa 2 cột; hàng ô số luôn kín, không hở ô.
- Không trang nào được tràn ngang.

## 5. Bảng và biểu đồ dài

> 🔒 **CHỐT thu gọn:** "dạng bảng đều thu gọn hết" (21/12/2026), "chốt ở đầu. hôm qua nhắc rồi." · `NutAnHien`

- Có nút **Ẩn ▴ / Hiện ▾**, mở trang thì thu gọn.
- Tiêu đề trang và tiêu đề cột đứng yên khi cuộn: `docs/giao-dien/tong-quan.md` mục 1.

## 6. Kiểm trước khi đưa người dùng xem

1. Chụp ảnh thật ở 390, 768, 1366, 1920 và 2560 px, tự xem từng ảnh.
2. Không tràn ngang, không có ô hở, chữ không gãy giữa từ.
3. Lê chuột thử vào thẻ, dòng bảng, nút; mở menu "⋯" trong bảng xem có đúng chỗ.
4. Gửi ảnh cho người dùng xem trước khi merge.

## 7. Giao diện theo mùa

> 🔒 **CHỐT giao diện theo mùa (23/12/2026):** người dùng xem ảnh, "ok. chốt" · nhánh `man-hinh`

> Người dùng yêu cầu (23/12/2026): "giao diện thay đổi theo mùa. Có thể bật tắt được", "Thêm ở trang tổng quan của mỗi thẻ luôn đi", "Có thêm ngày lễ được không" · `src/api/mua.rs`, `src/server/mua.rs`, `src/components/mua.rs`, `cai_dat_ung_dung/theo_mua.rs`, `tai_khoan/theo_mua.rs`, migration 0047

> 🔒 **CHỐT đổi sang ảnh chụp thật, chuyển động 3D (27/12/2026):** "lấy trực tiếp từ web site thiết kế, đừng tự vẽ", "ngày tết thay đổi mỗi ngày một giao diện", "tông nền trang web đổi theo tone nền giao diện", "độ nét chứ không phải đậm và rực rỡ", "ok. làm đi. luôn mở ở trang tổng quan", "phải có hiệu ứng 3d", "pháo hoa thì phải là pháo hoa có hiệu ứng nổ", "như đang búp nở thành hoa" · nhánh `chen-anh-nhieu-file`, migration 0075

- **Ảnh nền** (`Canh`, `src/api/mua_canh.rs`): ảnh chụp thật, sắc nét, không phủ màu, không làm mờ. Hiện ở đầu Trang chủ, đầu mọi trang Tổng quan, trang đăng nhập (kín màn hình, ô đăng nhập nằm bên phải). Nguồn ảnh: `nguon-anh-mua.md`.
- **Tết mỗi ngày một ảnh:** 23 tháng Chạp tới mùng 7. Ngày lễ khác mỗi lễ một ảnh. Ngày thường mỗi tháng một danh lam thắng cảnh.
- **Tông nền:** nền trang và menu của cả app đổi theo tông ảnh (`#mua-tong`). Tắt giao diện theo mùa thì về màu cũ.
- **Chuyển động 3D** (`public/xem/mua/canh3d.js`): cảnh trong ảnh tự động ("cảnh động mới được nhé"): mây trôi, cây và cờ lay, đèn lồng đung đưa, nước gợn, thuyền bập bềnh; chỗ gần, chỗ xa dịch khác nhau; đèn đêm lấp lánh; sương trôi; pháo hoa nổ, tàn rủ xuống; búp sen bung từng cánh; mai, đào nở rồi rơi; hình rơi xoay 3D. Máy đặt "giảm chuyển động" hoặc không có WebGL thì hiện ảnh tĩnh.
- Trang bảng, form không có ảnh, chỉ đổi tông nền. Hình không chặn thao tác (`pointer-events: none`).
- Trang Tổng quan của ứng dụng mới dùng `overview_page` và đường dẫn kết thúc bằng `/tong-quan` thì tự có, không phải làm thêm.
- Admin: Cài đặt › Cài đặt giao diện › Giao diện theo mùa: công tắc cho cả app; hàng ô chọn luôn hiện gồm **Tất cả** và từng loại, bấm là lưu ngay (người dùng 29/12/2026: "chổ chọn tất cả giao diện, chổ tắt từng loại giao diện"); từng ngày lễ đổi được ngày, hiệu ứng, câu chúc, ảnh nền, Xem thử 8 giây; dòng **Ngày thường** tắt riêng được; **+ Thêm ngày lễ** (tối đa 50, lặp hằng năm hoặc một lần), xóa được ngày tự thêm, mùa có sẵn chỉ tắt. Mọi thay đổi có trong Nhật ký.
- Mỗi người tự tắt ở Cài đặt › Tài khoản của tôi.
- Tết, Giỗ Tổ, Vu Lan, Trung thu: app tự tính ngày âm lịch (`src/api/am_lich.rs`). Admin nhập ngày riêng thì dùng ngày đó, qua ngày rồi thì tự tính lại. Trùng ngày thì ngày tự thêm được ưu tiên.

## 8. Công tắc

Dùng chung `CongTac` (`src/components/ui/cong_tac.rs`), không vẽ công tắc mới.

## 9. Trang đăng nhập, đổi mật khẩu

> 🔒 **CHỐT trang đăng nhập nền sáng, nổi khối (23/12/2026):** người dùng xem ảnh, "ok. chốt" · nhánh `man-hinh`

> Người dùng yêu cầu (23/12/2026): "trang đăng nhập hiện đang không có hiệu ứng 3d, lại còn màu xanh xấu xí nữa" · `src/components/auth_shell.rs`, `src/components/form.rs`

- Nền sáng, thẻ trắng nổi khối, dải tên màu xanh ngọc của app, nút nổi và lún khi bấm. Không dùng nền tối.

## 10. Điểm tự chọn

Người làm tự chọn, người dùng đã xem ảnh và chốt cả bản ngày 23/12/2026; muốn đổi thì sửa ở đây:

- Ngày và câu chúc của các mùa có sẵn; hình rơi hai lượt ở trang có số liệu; màu nền trang đăng nhập.
- Các mức màu ở mục 3, gồm mốc 1,5 lần trung bình.
- Khung lớn đứng yên, chỉ có bóng.
- Độ cao khi nổi (2–4 px) và độ phóng to trong biểu đồ (2%).
- Mốc 1024 px, 1600 px và cỡ chữ ở mục 4.

## Quy tắc chung người dùng chốt 24/12/2026 (áp dụng cho cả hai app)

> 🔒 "khi để chuôt hoặc dòng này được làm nổi thì hiện lên ảnh của thiết bị. khi ấn chuột hoặc chọn thì hiện lên bảng chi tiết. điều này áp dụng chung cho cả 2 app"
> 🔒 "nếu có thẻ nội dung tổng quan luôn ưu tiên mở trước"
> 🔒 "luôn tạo bong bóng thông báo. áp dụng cho 2 app"

- Danh sách thiết bị: rê chuột vào dòng thì hiện ảnh, bấm chỗ nào trên dòng cũng mở chi tiết.
- Ứng dụng có Tổng quan thì mở Tổng quan trước. Có test giữ ở `components::nav`.
- Tính năng mới, dữ liệu mới phải có bong bóng. Cách làm: `quan-tri.md`, mục Bong bóng thông báo.

## Ảnh trong danh sách, con trỏ khi kéo (người dùng, 29/12/2026)

- Danh sách nào có ảnh thì hiện **ảnh thật cao bằng dòng**, không ghi "📷 1", không dùng nút nhỏ. Ảnh không làm dòng cao thêm. Rê chuột vào dòng hiện ảnh lớn; bấm hoặc chạm vào ảnh thì phóng to, nhiều ảnh thì ghi số ở góc. Dùng `AnhDong`, `XemNhanh`, `KhungXemNhanh` (`src/components/anh/`), không viết riêng từng trang. Dòng có ô đang gõ (Kiểm kê): chỉ hiện khi rê vào ảnh hoặc tên (điểm tự chọn).
- Chỗ kéo thả: rê vào là **bàn tay mở** (`cursor-tay-mo`), giữ chuột là **bàn tay nắm** (`cursor-tay-nam`), trắng viền đen giống bàn tay của con trỏ (hình Phosphor Icons, MIT). Không dùng `draggable` của trình duyệt vì lúc kéo không đổi được con trỏ. Góc để đổi cỡ giữ mũi tên hai đầu.
- Nút bị ẩn vì thiếu cài đặt thì hiện lý do ở đúng chỗ đó; người sửa được thì có đường tới Cài đặt.
- **Lưu, bật tắt, đổi thứ tự, chọn tab con: không tải lại cả trang, không nhảy lên đầu, khung đang mở vẫn mở**, ô khác đang sửa dở không mất. Link trong cùng trang đặt `scroll=false`; danh sách sắp xếp được dùng `<For>` theo khóa; không gọi `hard_navigate` để làm mới dữ liệu.

## Tiến độ khi lưu lâu (người dùng, 26/12/2026)

"thêm tiến độ khi thực hiện các thao tác lưu lâu"

- **Chỉ Admin thấy thanh này** (người dùng, 26/12/2026: "Hiện thanh chỉ admin thôi"); máy chủ trả 403 cho vai trò khác.
- Yêu cầu ghi quá 1 giây chưa xong thì thanh tiến độ hiện ở cuối màn hình, mọi trang, không phải thêm gì ở từng nút.
- Biết tổng số thì ghi `340/1.000 · 34%`; chưa biết thì ghi số giây đã chạy. **Không tự đặt số phần trăm.**
- File từ 1 MB gửi lên thì ghi số MB đã gửi. Ảnh gửi từng tấm thì trang tự đếm ("Đang gửi ảnh 1/3").
- Việc mới chạy lâu ở máy chủ: gọi `crate::server::tien_do::bao("Đang …", xong, tong)` trong vòng lặp. Sang luồng khác (`spawn_blocking`) thì mang theo `tien_do::ma()` và bọc bằng `tien_do::trong`.
- Code: `src/server/tien_do.rs`, `public/xem/tien-do.js`.

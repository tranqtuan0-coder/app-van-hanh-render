# CLAUDE.md — đọc trước khi làm bất cứ việc gì

Dự án: app nội bộ quản lý kỹ thuật (Rust, Leptos 0.8, axum, sqlx 0.8 Postgres/Neon, deploy Render gói free).

## Đọc theo thứ tự
1. `docs/tien-do.md` — đã làm / đang làm / làm tiếp gì. Không làm trùng việc ở mục "Đã xong". Mọi việc còn lại: `docs/viec-con-lai.md`.
2. `docs/quy-trinh-repo.md` — quy tắc bắt buộc (repo, deploy, ghi lỗi, tối ưu code mục 5.1, cách làm việc mục 7).
3. `read.md` — kiến trúc code và Nhật ký lỗi (L001…).
4. `docs/giao-dien/tieu-chuan-thiet-ke.md` — **tiêu chuẩn thiết kế chung, đọc trước khi vẽ hoặc viết giao diện**; rồi `docs/giao-dien/<ứng dụng>.md` — giao diện đã chốt của phần sắp làm.

## Quy tắc cứng (chi tiết ở các file trên)
- Trả lời tiếng Việt; người dùng là **anh**, AI xưng **em**. Nội dung chưa kiểm chứng gắn nhãn [Suy luận] / [Suy đoán] / [Chưa xác minh].
- Đã có thông tin trong docs thì làm luôn, đọc lại file trước khi làm; không hỏi lại, không nhắc câu hỏi cũ. Điểm tự chọn phải ghi ra cho người dùng duyệt.
- Repo này là repo dev. Repo deploy cũ `techvvk2025/technical`: **không đẩy nữa**. Không push `--force` / `--mirror`.
- **Deploy khi người dùng yêu cầu** (người dùng 24/12/2026: "e tự deploy qua git này cho anh khi a yêu cầu"): đẩy `main` đã duyệt sang `tranqtuan0-coder/app-van-hanh-render` bằng `git push render main`. Mỗi lần đẩy cần một lần người dùng yêu cầu; không tự đẩy. Các bước: `docs/quy-trinh-repo.md` mục 3.1.
- Repo public: không đưa ID thật, khóa, mật khẩu, email thật, tên khách thật, PDF BEO thật vào repo/docs.
- **Không tự tạo thông tin, không báo cáo sai sự thật:** chỉ báo "đã xong" khi đã kiểm thật và ghi rõ kiểm bằng gì; đọc docs đúng chữ, chữ chưa rõ thì hỏi.
- **KHÔNG ÉP CỨNG NỘI DUNG FILE CỦA NGƯỜI DÙNG TRONG CODE** (người dùng chốt 28/12/2026: "VIỆC THÊM NGUỒN LÀ CÓ KIỂM TRA VÀ CHỌN CỘT HIỂN THỊ NỘI DUNG. KHÔNG ÉP CỨNG BẤT KỲ 1 FILE NỘI DUNG NÀO Ở TRONG CODE"). Tên cột, vị trí cột, tên tab, nhóm, loại, bộ phận, đầu mã là dữ liệu của người dùng: app đọc file, đề nghị, người dùng chọn. Không từ chối file vì tên cột khác. So tên cột và ID không phân biệt hoa thường, khoảng trắng thừa; ID viết kiểu nào cũng nhận. File thiếu cột app cần để tính: cho chọn "Tính trên app" hoặc "Bỏ qua". Nhãn và mục của bộ lọc lấy đúng chữ trong file (file ghi "Bộ phận" thì bộ lọc ghi "Bộ phận"). Làm đúng ngay từ đầu theo `docs/quy-trinh-repo.md` mục 5.3.
- **Đơn giản trước** (người dùng đồng ý 25/12/2026, 3 dòng này): viết ít code nhất đủ giải quyết; không thêm tính năng, tùy chọn, lớp trừu tượng không ai yêu cầu.
- **Sửa đúng chỗ:** chỉ đụng dòng liên quan đến yêu cầu, theo cách viết sẵn có; thấy chuyện khác thì ghi ra, không tiện tay sửa. Chỉ dọn phần thừa do chính mình tạo ra.
- **Làm theo mục tiêu kiểm được:** sửa lỗi thì viết test dựng lại lỗi trước, rồi sửa cho đạt; việc nhiều bước thì ghi mỗi bước kiểm bằng gì.
- **Dùng bộ kỹ năng Superpowers cho mọi việc** (người dùng yêu cầu 28/12/2026): việc hợp kỹ năng nào thì mở kỹ năng đó trước khi làm. Quy tắc trong file này đứng trước kỹ năng: việc đã chốt thì làm luôn, chỉ hỏi khi cần người dùng quyết. Phiên không có plugin thì báo người dùng.
- Lỗi ghi vào `read.md` Nhật ký lỗi; "Đã xong" chỉ khi người dùng xác nhận.
- **Thẻ ở Trang chủ và ô, khối ở mọi trang Tổng quan đều phải tô màu và thống nhất một kiểu, kể cả app mới, làm ngay từ đầu** (người dùng chốt 23/12/2026): **màu theo nội dung của từng ô, không tô cả trang một màu** (trễ hạn đỏ, đã hoàn thành xanh lá…), tên mục ở trên, số ở dưới. Cách làm: `docs/giao-dien/tieu-chuan-thiet-ke.md` mục 1.
- **Hiệu ứng nổi khối thống nhất toàn app** (người dùng chốt 23/12/2026): thẻ nhỏ thêm lớp `the-noi`, dòng/ô/cột biểu đồ dùng `noi-3d` + `thanh-3d`; nút, dòng bảng, khung lớn có sẵn. Quy tắc: `docs/giao-dien/tieu-chuan-thiet-ke.md` mục 2.
- **Kích thước trong class viết bằng rem, không viết px** (chữ to dần từ màn hình 1600 px; 13px = `0.8125rem`).
- Code tối ưu ngay khi viết; giữ `RUSTFLAGS="--cfg erase_components"` trong `Dockerfile` và hai bước dựng lần lượt (người dùng yêu cầu RAM khi dựng tối đa **4 GB**, phần code lớn phải đo trước khi merge). App chia 6 khối `src/nen.rs` → `src/the.rs` → `src/the_hai.rs`; `src/ho_tro.rs` → `src/khoi_bao_cao.rs` → `src/lib.rs`, khối dưới không gọi ngược lên khối trên: `docs/quy-trinh-repo.md` mục 5.1.
- **Nhận yêu cầu nào của người dùng là ghi ngay vào Sổ yêu cầu ở `docs/viec-con-lai.md`**: nguyên văn, chia bước, trạng thái từng bước (người dùng yêu cầu 27/12/2026).
- **Trước khi viết code và trước khi merge: so với mục chốt trong docs**, gồm bảng quy tắc áp mọi trang ở `docs/quy-trinh-repo.md` mục 5.4. Muốn làm khác thì hỏi người dùng trước (L073).
- **Trước mỗi lần merge phải đo tốc độ với database ở xa** (`docs/quy-trinh-repo.md` mục 5.1, L062).
- **Xong mỗi phần (merge vào `main`) hoặc có câu trả lời mới của người dùng: cập nhật `docs/tien-do.md` ngay.**

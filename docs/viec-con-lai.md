# VIỆC CÒN LẠI (một chỗ duy nhất)

> Người dùng yêu cầu 26/12/2026: "gom về 1 docs". Mọi việc chưa làm, chờ chốt, chờ thử, chờ duyệt ghi ở **file này**; file khác chỉ trỏ về đây.
> Xong việc nào thì xóa dòng đó ở đây và ghi vào `tien-do.md` mục 5. Phát sinh việc mới thì thêm vào đây.
> Đối chiếu với code ngày 26/12/2026, bản `e57f2a2`.

| Nhóm | Số việc |
|---|---|
| A. Làm được ngay, không cần người dùng | 3 |
| B. Cần người dùng chốt hoặc gửi thông tin | 10 |
| C. Đã có code, chờ thử với dữ liệu, máy thật | 7 |
| D. Điểm tự chọn đang chạy trong app, chờ duyệt | 10 nhóm |

## A. Làm được ngay (theo thứ tự)

1. **Chèn ảnh vào ô: nhiều file, nhiều tab một lượt.** Hiện mỗi lần một file, một tab; quy tắc 5.2 của `quy-trinh-repo.md` yêu cầu mọi file dạng bảng đều lấy được nhiều.
2. **Hàng chờ ghi Sheet có thể mất** khi database đứt đúng giữa lúc lưu dữ liệu và lúc ghi hàng chờ (`read.md` L053).
3. **Đo RAM lúc app chạy** khi mở vài file 30–40 MB cùng lúc ở Chèn ảnh. Chưa đo.

## B. Cần người dùng chốt hoặc gửi thông tin

1. **Chỉ số điện tòa nhà:** tên các cột thật trên Sheet. Trang đang ghi "Chờ bổ sung" (`nang-luong.md`, G5).
2. **Ảnh, hồ sơ lưu lên Google Drive** (L051). Đề xuất A: nút "Kết nối Google Drive", Admin đăng nhập một lần, file tính vào dung lượng tài khoản đó. B: Shared drive, cần Google Workspace. Kèm theo: màn ảnh nào còn chưa ưng.
3. **3 cột Sheet MAINTENANCE REQUIRED** (BP TECH XÁC NHẬN, PHẢN HỒI TỪ BP KỸ THUẬT, KẾT QUẢ). Đề xuất: chỉ ghi khi có người thao tác thật trong app.
4. **Duyệt ghi Sheet hai lần:** việc đã duyệt trong app có bỏ bước duyệt lần hai ở Chờ duyệt ghi Sheet không. Hiện vẫn duyệt từng dòng (`tool-ho-tro.md`).
5. **Nhiều file cùng loại đang bật** (ví dụ hai file Danh sách thiết bị): dòng mới ghi vào file nào. Hiện app để chờ và báo "chưa rõ ghi vào file nào".
6. **ID thiết bị bị sửa thẳng trên Sheet:** app chưa nhận ra thiết bị cũ, coi là thiết bị mới. Cần chốt cách xử lý vì không được thêm cột.
7. **Tên miền dùng lâu dài** của app, nên có trước khi in tem QR hàng loạt: đổi tên miền thì tem đã in không quét được.
8. **Chặn khóa Google lọt vào repo, bản build.** Đề xuất thêm `secrets`, `google-sa*.json`, `*service-account*.json` vào `.dockerignore`; `*service-account*.json` vào `.gitignore`; lỗi 400 dạng HTML của Google không báo nhầm thành "sai tên tab".
9. **Nhãn "Chờ nhà thầu"** trên thẻ phiếu sửa chữa. Đề xuất giữ.
10. **Thiết bị, lần bảo trì thêm tay trước khi có ghi ngược Sheet:** có ghi bù lên Sheet không. Hiện không tự ghi bù.

## C. Đã có code, chờ thử thật

1. **Render:** bản `e57f2a2` đã đẩy 26/12/2026; đã build hay chưa [Chưa xác minh]. Lần trước hết phút build (L045).
2. **Google Sheet thật:** khóa Google phải là Người chỉnh sửa ở Danh sách thiết bị, Lịch sử bảo trì, Lịch sử sửa chữa, 4 file Năng Lượng, các file Dữ liệu chung Hai chiều. Thử ghi, sửa, duyệt trong một ngày.
3. **Link thư mục Drive thật; ảnh AppSheet thật; Chèn ảnh vào file trên Drive thật** (`tool-chep-anh.md`).
4. **Điện thoại thật:** quét tem QR, chụp ảnh, xuất file trên iPhone.
5. **Hộp thư BEO thật:** tự quét mail, từ khóa BEO theo nhóm.
6. **Người theo dõi sửa dòng của mình:** chưa bấm thử trên màn hình ở Hồ sơ và thẻ tự tạo.
7. **Lỗi đã sửa, chờ người dùng xác nhận:** trạng thái từng lỗi ở `read.md`, Nhật ký lỗi. Còn tìm nguyên nhân: L023 (Google 403, kiểm chia sẻ Sheet), L024 (ExclusiveLock, xem `DATABASE_URL` có `-pooler` không). Chờ thử trên máy cá nhân: L006, L046.

## D. Điểm tự chọn chờ duyệt

App đang chạy theo các điểm này. Người dùng duyệt gộp hoặc nói điểm nào cần đổi.

| Phần | Chi tiết ở | Các điểm |
|---|---|---|
| Đổi ID thiết bị; Tên, ID khác nhau | `tool-ho-tro.md` | 8 + 5 |
| Tạo mã QR đợt 1 | `tool-ho-tro.md` | 11 (2 điểm khác đã đổi theo yêu cầu) |
| Chuyển đổi dữ liệu | `tool-ho-tro.md` | giới hạn, quyền ghi, lịch sử, bảng tự sinh |
| Dữ liệu chung | `quan-tri.md`, `tool-ho-tro.md` | 10 + 8 + 10, lịch tự đồng bộ |
| Ghi ngược Sheet; tách quyền; Xem thử; Thông báo | `quan-tri.md` | 7 + 7, Xem thử, 4 |
| Năng Lượng | `nang-luong.md` | 10 + 9 + 6, cách tính trung bình |
| Bảo trì | `bao-tri.md` | ảnh thiết bị, sửa trong danh sách, Người thực hiện |
| Sửa chữa | `sua-chua.md` mục 4 | điểm 22/12, cách nhận dòng, Xuất file, tách quyền |
| Hồ sơ, Hướng dẫn vận hành | `ho-so.md` | 9 + 14 |
| Lịch tiệc, CHECKS-CC-DC, Tổng quan, khung ảnh | `lich-tiec.md`, `task-ccdc-cai-dat.md`, `tong-quan.md`, `read.md` 9n | Lịch tuần 3, CHECKS-CC-DC 13 + bản điện thoại + nhóm thiết bị, Tổng quan 6 + 5 + biểu đồ + thứ tự thẻ, khung ảnh 12 |

## Không làm

- Form QR ghi vào nhiều tab: mỗi form chỉ cần một nơi lưu [Suy luận]; làm khi người dùng yêu cầu.
- Đẩy sang repo deploy: chỉ khi người dùng yêu cầu từng lần.

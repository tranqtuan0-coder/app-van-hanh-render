# Quy trình repo, deploy và ghi lỗi

Ghi ngày 19/12/2026 theo yêu cầu của người dùng. Mọi người và mọi AI làm việc với dự án phải đọc file này trước.

> **📌 TIẾN ĐỘ VÀ BÀN GIAO: `docs/tien-do.md`** (người dùng yêu cầu 22/12/2026) — đọc đầu tiên để biết đã làm / đang làm / làm tiếp gì. Xong mỗi phần hoặc có câu trả lời mới của người dùng thì **cập nhật ngay**, để người khác nhận việc đọc là làm tiếp được, không làm trùng.

> **YÊU CẦU MẶC ĐỊNH, BẮT BUỘC** (áp dụng cho mọi docs, `read.md`, README và mọi câu trả lời trong chat):
> - Một khối code chép **một lần** → để chung **một ô**.
> - Nhiều lệnh chạy **lần lượt** → **mỗi lệnh một ô riêng**, đánh số **Lệnh 1, Lệnh 2…** theo đúng thứ tự làm, ghi lệnh để làm gì và kết quả đúng trông thế nào.
> - Trước lệnh đầu tiên ghi rõ chạy ở đâu (mở chương trình nào, đứng ở thư mục nào).
> - Mỗi bước thao tác ghi rõ vào từ đâu, bấm vào đâu, chọn gì (chi tiết ở mục 6).
> - **Thư mục:** thư mục đã có thì dùng luôn, không tạo thêm thư mục con trùng tên bên trong (ví dụ không có `E:\technical-dev\technical-dev`). Thư mục code chính trên máy là **`E:\technical-dev`**; lệnh `git clone` tải thẳng vào đó.

> **⚠ VIẾT CODE PHẢI TỐI ƯU NGAY TỪ ĐẦU, KHÔNG ĐỢI LỖI MỚI LÀM** (người dùng yêu cầu 22/12/2026; chi tiết mục 5):
> - Đây là hướng viết code, không phải cách chữa lỗi: mọi code mới chọn cách tốn ít tài nguyên (RAM khi build, thời gian build, tốc độ chạy) ngay khi viết.
> - Cờ `ENV RUSTFLAGS="--cfg erase_components"` trong `Dockerfile` là cấu hình mặc định của dự án, không xóa (đo 22/12/2026: build cần ~4,7 GB thay vì ~12,5 GB; `read.md` L029).
> - **Mức RAM khi dựng app: tối đa 4 GB** (người dùng yêu cầu 23/12/2026: "Giảm xuống còn 4gb. Chấp nhận build lâu hơn"; thay mức 7 GB trước đó). App dựng thành 6 khối lần lượt (mục 5.1). Lúc mới tách, còn 3 khối: dựng trọn trong giới hạn cứng 4 GB, cao nhất **2.967 MB** (trước đó 5.913 MB), 33 phút trên máy thử. Số đo mới nhất: `read.md` mục 9v.
> - Phần code lớn (thẻ/tính năng mới, thư viện mới trong `Cargo.toml`): đo bộ nhớ build trước khi merge, ghi số đo vào báo cáo; không đợi Render báo hết bộ nhớ mới đo.

> **⚠ KHÔNG TỰ TẠO THÔNG TIN, KHÔNG BÁO CÁO SAI SỰ THẬT** (người dùng yêu cầu 22/12/2026):
> - Chỉ báo "đã làm / đã xong" khi đã kiểm thật, và ghi rõ đã kiểm bằng gì, ở đâu (máy tính hay điện thoại, ảnh nào, test nào). Chưa kiểm phần nào thì nói rõ phần đó chưa kiểm.
> - Đọc docs đúng chữ đã ghi, không tự suy ra ý khác (ví dụ "bỏ dòng … trên tiêu đề" không có nghĩa là bỏ hẳn). Chữ chưa rõ thì hỏi, không tự quyết rồi báo như đã chốt.
> - Không tự đặt thêm nội dung (chữ trên nút, tên, số…) rồi trình bày như có trong bản vẽ; cái tự đặt phải ghi "điểm tự chọn".

## 1. Các repo: một repo dev, một repo deploy, một repo deploy cũ

| Repo | Vai trò | Quy tắc |
|---|---|---|
| `tranqtuan0-coder/app-van-hanh-render` | **Repo deploy** (từ 24/12/2026). Render đã trỏ sang repo này chưa: [Chưa xác minh]. | Chỉ nhận code đã xong và đã được người dùng duyệt. Claude đẩy `main` sang khi người dùng yêu cầu (mục 3.1). Không phát triển trực tiếp ở đây. Repo để Public: không có khóa, mật khẩu, tên khách, email thật. |
| `techvvk2025/technical` | **Repo deploy cũ.** | Không đẩy nữa. |
| `techvvk2025/technical-dev` | **Repo thử nghiệm.** Phát triển, kiểm tra, nghiên cứu tính năng mới. | Làm mọi việc ở đây. Xong và được duyệt mới đồng bộ sang repo deploy. |

- Repo cũ `tranqtuan0-coder/tech-gop-new`: **không dùng nữa, không thao tác gì** (không đọc để làm việc, không push, không merge).
- Đẩy sang repo deploy do Claude làm, mỗi lần cần một lần người dùng yêu cầu (mục 3.1). Không có đồng bộ tự động.
- **Cấm dùng `git push --mirror` và `git push --force`** sang repo deploy: hai lệnh này ghi đè và có thể xóa commit đang có ở repo deploy (ngày 18/12/2026 lệnh `--mirror` đã xóa commit `00a8691` của `technical`).

## 2. Tạo repo thử nghiệm (làm một lần)

Chép **toàn bộ** repo deploy (mọi nhánh, mọi commit). Chỉ chạy `nhánh main` thì không ảnh hưởng đến chạy trên máy (app chạy từ `main`), nhưng ngày 19/12/2026 còn 4 nhánh cũ có 8 commit chưa vào `main` (`banquet-source-in-settings`, `fix-plan-filters-clone`, `fix-segmented-wrap`, `task-104-sheet-sources-ui`), nên chép hết để không mất code.

**Bước 2.1. Tạo repo trống trên GitHub**
1. Mở trình duyệt, vào `https://github.com`. Góc trên phải, bấm vào **hình tròn ảnh đại diện**: dòng đầu phải là `techvvk2025`. Nếu không, bấm **Sign out** rồi đăng nhập lại bằng `techvvk2025`.
2. Góc trên phải, bấm nút **+** (cạnh ảnh đại diện) → **New repository**.
3. **Owner**: `techvvk2025`. **Repository name**: `technical-dev`.
4. Chọn **Private**.
5. Phần **Initialize this repository with**: để trống hết (không tick README, không chọn .gitignore, không chọn License). Repo phải trống, nếu không bước 2.2 sẽ lỗi.
6. Bấm nút xanh **Create repository** ở cuối trang.

**Bước 2.2. Chép toàn bộ code sang**

Mở PowerShell: bấm nút **Start** của Windows → gõ `PowerShell` → bấm **Windows PowerShell**. Chạy **từng lệnh một**, theo đúng thứ tự: dán một lệnh → bấm **Enter** → chờ chạy xong (hiện lại dòng `PS ...>`) → mới dán lệnh tiếp theo.

Lệnh 1. Vào ổ `E:` (thư mục tạm sẽ nằm ở `E:\tam-chep.git`, xóa ở Lệnh 6):
```
cd E:\
```

Lệnh 2. Tải bản sao đầy đủ của repo deploy:
```
git clone --mirror https://techvvk2025@github.com/techvvk2025/technical.git tam-chep.git
```

Lệnh 3. Vào thư mục vừa tải:
```
cd tam-chep.git
```

Lệnh 4. Đẩy toàn bộ sang repo thử nghiệm:
```
git push --mirror https://techvvk2025@github.com/techvvk2025/technical-dev.git
```
- Nếu hiện hộp **Connect to GitHub**: bấm **Sign in with a code** → mở `https://github.com/login/device` bằng tài khoản `techvvk2025` → nhập mã 8 ký tự → **Continue** → **Authorize** → quay lại PowerShell chờ chạy xong.
- Các dòng `! [remote rejected] refs/pull/...` là bình thường (ref của PR, GitHub không cho đẩy), không phải lỗi.
- `--mirror` **chỉ được dùng ở bước này**, vì repo đích là repo mới và trống. Không bao giờ dùng `--mirror` để đẩy sang repo deploy.

Lệnh 5. Ra khỏi thư mục tạm:
```
cd ..
```

Lệnh 6. Xóa thư mục tạm:
```
Remove-Item -Recurse -Force tam-chep.git
```

**Bước 2.3. Tạo thư mục làm việc có 2 remote** (vẫn trong PowerShell, đứng ở `E:\`; chạy từng lệnh một)

Có 2 trường hợp, làm **một** trong hai:

**Trường hợp A — thư mục `E:\technical-dev` đã có sẵn và đang trống.** Dùng luôn thư mục đó, không tạo thêm:

Lệnh 1A. Vào thư mục chính. Dòng nhắc phải đổi thành `PS E:\technical-dev>`:
```
cd E:\technical-dev
```

Lệnh 2A. Tải code vào ngay thư mục đang đứng (dấu chấm `.` ở cuối nghĩa là "thư mục này"):
```
git clone https://techvvk2025@github.com/techvvk2025/technical-dev.git .
```

**Trường hợp B — chưa có thư mục `E:\technical-dev`.** Lệnh clone tự tạo thư mục:

Lệnh 1B. Tải code, tự tạo thư mục `E:\technical-dev`:
```
git clone https://techvvk2025@github.com/techvvk2025/technical-dev.git E:\technical-dev
```

Lệnh 2B. Vào thư mục code. Dòng nhắc phải đổi thành `PS E:\technical-dev>`:
```
cd E:\technical-dev
```

Sau đó, cả hai trường hợp làm tiếp:

Lệnh 3. Thêm địa chỉ repo deploy (đặt tên là `deploy`):
```
git remote add deploy https://techvvk2025@github.com/techvvk2025/technical.git
```

Lệnh 4. Kiểm tra:
```
git remote -v
```
Kết quả phải có 4 dòng: 2 dòng bắt đầu bằng `origin` (có chữ `technical-dev`) và 2 dòng bắt đầu bằng `deploy` (có chữ `technical.git`).

- Lệnh 3 báo `error: remote deploy already exists.` nghĩa là máy **đã nối sẵn** với repo deploy (ghi 20/12/2026, máy người dùng đã có). Không phải lỗi: bỏ qua Lệnh 3, chạy Lệnh 4 để xem.
- Chữ `techvvk2025@` trong địa chỉ: git đăng nhập GitHub bằng tài khoản `techvvk2025` cho repo đó. Hai repo cùng tài khoản nên một lần đăng nhập dùng được cho cả hai.

## 3. Đồng bộ bằng tay: repo thử nghiệm → repo deploy cũ

> Các lệnh ở mục 3 đẩy sang `techvvk2025/technical`, repo deploy cũ, **không đẩy nữa** (mục 1). Giữ lại để tra. Cách đẩy đang dùng: mục 3.1.

Chỉ làm khi tính năng đã xong và người dùng đã duyệt. Mở PowerShell, chạy **từng lệnh một** theo thứ tự.

**Trước khi làm (một lần):** chạy `git remote -v` (mục 2.3, Lệnh 4). Có 2 dòng `deploy … technical.git` là đã nối, làm tiếp được. Chưa có thì làm mục 2.3, Lệnh 3. Nếu tên ở đầu dòng không phải `deploy`, thay chữ `deploy` trong các lệnh dưới bằng tên đó.

**`git pull` và `git pull origin main` khác gì (người dùng hỏi 20/12/2026):** khi đang đứng ở nhánh `main`, hai lệnh cho **cùng kết quả**. `git pull` lấy bản mới của **nhánh đang đứng** từ nhánh GitHub mà nó đã nối sẵn (`main` tạo từ `git clone` nối sẵn với `origin/main`). `git pull origin main` ghi rõ lấy từ `origin`, nhánh `main`. Nếu máy đang đứng ở nhánh khác (ví dụ `check-thiet-bi`), `git pull` lấy bản mới của nhánh đó chứ không phải `main`. Vì vậy luôn chạy `git checkout main` trước (Lệnh 2).

Lệnh 1. Vào thư mục code:
```
cd E:\technical-dev
```

Lệnh 2. Chuyển sang nhánh `main`:
```
git checkout main
```

Lệnh 3. Lấy code mới nhất của repo thử nghiệm:
```
git pull --ff-only origin main
```

Lệnh 4. Lấy thông tin mới nhất của repo deploy:
```
git fetch deploy
```

Lệnh 5. Đẩy sang repo deploy:
```
git push deploy main
```
- **Thành công:** dòng cuối dạng `abc1234..def5678  main -> main` (số đầu là commit cũ của repo deploy, số sau là commit mới nhất của repo thử nghiệm). Render tự build (nếu Auto-Deploy bật); nếu không: vào `dashboard.render.com` → bấm vào dịch vụ → góc trên phải **Manual Deploy** → **Deploy latest commit**.
- **Hiện cửa sổ đăng nhập GitHub:** đăng nhập bằng tài khoản `techvvk2025` (tài khoản có quyền ghi vào `techvvk2025/technical`), cách làm như mục 2.2, Lệnh 4.
- **Báo `Permission denied to <tên>` hoặc `403`:** máy đang nhớ một tài khoản GitHub khác. Bấm nút **Start** của Windows → gõ `Credential Manager` → mở → chọn **Windows Credentials** → tìm dòng **git:https://github.com** → bấm vào → **Remove**. Chạy lại Lệnh 5, đăng nhập bằng `techvvk2025`. (Chưa gặp thực tế trên máy người dùng; ghi sẵn để tra.)
- **Sau khi đẩy:** vào `dashboard.render.com` → bấm vào dịch vụ `technical-vo-van-kiet` → tab **Events**: thấy một lần deploy mới; chờ trạng thái **Live** (khoảng 18–20 phút ở gói miễn phí, xem README mục C5), rồi mở app kiểm tra theo README mục C10.
- **Bị từ chối** (`rejected (fetch first)` hoặc `non-fast-forward`): repo deploy có commit mà repo thử nghiệm chưa có. **Không dùng `--force`.** Làm tiếp 3 lệnh dưới, từng lệnh một:

Lệnh 6. Gộp commit của repo deploy vào:
```
git merge deploy/main
```
Nếu báo `CONFLICT` (xung đột): dừng lại, ghi lỗi theo mục 4, hỏi người viết code.

Lệnh 7. Đẩy bản đã gộp lên repo thử nghiệm:
```
git push origin main
```

Lệnh 8. Đẩy lại sang repo deploy:
```
git push deploy main
```

### 3.1. Claude đẩy sang repo deploy `app-van-hanh-render` (khi người dùng yêu cầu)

1. Chỉ đẩy `main` đã duyệt; `git status` sạch, `main` trùng `origin/main`.
2. Soát phần sắp đẩy (`git diff render/main..main`): không có khóa, mật khẩu, tên khách, email thật.
3. Đo RAM bản chính thức nếu có phần code lớn (mục 5.1).
4. `git fetch render main`, kiểm `render/main` nằm trong `main`, rồi `git push render main`. Không `--force`, không `--mirror`. Bị từ chối thì dừng và báo người dùng.
5. Đối chiếu `git ls-remote render refs/heads/main` với `main`, báo số commit. Trạng thái build trên Render do người dùng xem ở tab Events.

## 4. Ghi lỗi (bắt buộc)

- Mọi lỗi từ lúc build đến lúc deploy tính năng đều ghi vào **`read.md`**, mục "Nhật ký lỗi".
- Mỗi lỗi ghi: ngày, nơi xảy ra (build máy / GitHub / Render / app), thông báo lỗi (bỏ khóa, mật khẩu, email thật), nguyên nhân, **từng cách đã thử** (kể cả cách không được), cách sửa cuối cùng.
- Lỗi đang xử lý ghi trạng thái **"Đang sửa"**. Sửa xong phải **hỏi người dùng xác nhận "đã xong"**; người dùng xác nhận rồi mới đổi thành **"Đã xong"**.
- Mục tiêu: người dùng lần đầu đọc `read.md` tự xử lý được lỗi và tự đổi giao diện mà không cần hỏi AI.

## 5. Sắp xếp file code

Mục đích: người dùng mới tự tìm đúng chỗ để sửa giao diện hoặc khắc phục lỗi, không tốn nhiều công.

Chia theo 3 dạng, mỗi dạng theo cấp bậc **chung → từng thẻ → từng form trong thẻ**:

| Dạng | Quy tắc |
|---|---|
| **Bảo mật** | Dùng chung một cơ chế cho mọi thẻ (đăng nhập, phân quyền, công tắc). Chỉ khi thẻ có trường hợp riêng mới tách phần riêng đó vào thư mục của thẻ. |
| **Giao diện** | Khối dùng chung (khung trang, menu, nút, hộp thoại…) để riêng; khối của từng thẻ để trong thư mục thẻ; từng form trong thẻ để file riêng bên dưới thẻ. |
| **Logic xử lý (code)** | Cùng cấp bậc như giao diện: xử lý dùng chung để riêng; xử lý của thẻ trong thư mục thẻ; xử lý riêng của form đi cùng form. |

- Một số file **bắt buộc dùng chung**, không tách theo thẻ được (do cách Rust/Leptos/sqlx hoạt động): danh sách đường dẫn trang (`src/app.rs`), danh sách app/tính năng và công tắc (`src/apps.rs`), thứ tự lớp bảo mật (`src/main.rs`), thư mục `migrations/` (đánh số tăng dần, chạy chung), `Cargo.toml`. Thêm thẻ/form mới phải đăng ký ở các file này; `read.md` ghi rõ phải sửa dòng nào.
- Áp dụng cho code mới từ ngày 19/12/2026. Code cũ chưa theo quy tắc thì chuyển dần; mỗi lần chuyển là một việc sửa code riêng, phải được người dùng đồng ý trước.
- `read.md` có bảng "Thẻ/tính năng → thư mục" để tra nhanh.

### 5.1 Tối ưu khi viết code (người dùng yêu cầu 22/12/2026)

- Tối ưu là yêu cầu khi viết, không phải việc làm sau khi có lỗi. Có hai cách viết cho cùng kết quả thì chọn cách tốn ít RAM/thời gian build và chạy nhanh hơn; ghi lý do chọn trong báo cáo.
- **Build:** giữ cờ `erase_components` và hai bước dựng lần lượt trong `Dockerfile`. **Người dùng yêu cầu 23/12/2026: RAM khi dựng tối đa 4 GB** ("Giảm xuống còn 4gb. Chấp nhận build lâu hơn"; thay mức 7 GB). Đo trên 4 GB thì không merge, phải tối ưu trước.
- **App dựng thành 6 khối, khối sau dùng khối trước, không gọi ngược lên** (code vẫn nằm trong `src/`, chỉ khai báo ở file gốc của khối):

| Khối | File gốc | Gồm | RAM cao nhất khi dựng (máy chủ, 23/12/2026) |
|---|---|---|---|
| Nền `khoi_nen` | `src/nen.rs`, `crates/nen` | phần dùng chung, đăng nhập, phân quyền, database, Google Sheet, phần máy chủ của Bảo trì | 1.969 MB |
| Thẻ `khoi_the` | `src/the.rs`, `crates/the` | Lịch tiệc, Hồ sơ, Năng Lượng | 2.538 MB |
| Thẻ hai `khoi_the_hai` | `src/the_hai.rs`, `crates/the_hai` | Sửa chữa, Vật tư, thẻ tự tạo. Dùng khối nền và khối thẻ (tách 27/12/2026) | 2.088 MB |
| Hỗ trợ `khoi_ho_tro` | `src/ho_tro.rs`, `crates/ho_tro` | Tool hỗ trợ (Dữ liệu chung, Chuyển đổi dữ liệu, Đổi ID thiết bị, Mã QR). Ngang hàng khối thẻ, hai khối không gọi nhau | tách 24/12/2026, cao nhất 1.560 MB; cả bản dựng cao nhất 2.411 MB (`read.md` 9r) |
| Báo cáo `khoi_bao_cao` | `src/khoi_bao_cao.rs`, `crates/bao_cao` | Thẻ Báo cáo (PowerPoint). Dùng khối nền và khối thẻ | 990 MB; cả bản dựng cao nhất 2.711 MB (27/12/2026) |
| Ứng dụng | `src/lib.rs`, `src/main.rs` | Trang chủ, các trang Bảo trì, Quản trị, bộ lập lịch, đường dẫn | 2.322 MB |

  - Thẻ mới: khai báo ở `src/the_hai.rs`; tool mới: `src/ho_tro.rs`. Khối nào đo được trên 3,5 GB thì tách thêm một khối mới (thêm `crates/<tên>/Cargo.toml` trỏ tới `src/<tên>.rs`), không đợi chạm 4 GB.
  - Module con của `server`, `api`, `components` thuộc khối nào thì khai báo ở khối đó: khối nền ghi trong `mod.rs`, khối trên ghi trong file gốc của khối.
  - Thư viện mới: thêm vào `Cargo.toml` của khối dùng nó.
  - Khối nền cần gọi phần ở khối trên (ví dụ đánh thức bộ lập lịch) thì đưa phần dùng chung xuống khối nền (`sync_schedule::wake`), không gọi ngược.
  - Chạy test phải có `--workspace`, nếu thiếu thì chỉ chạy test của khối ứng dụng.
- Mỗi phần code lớn: đo RAM dựng bản chính thức (hai lệnh như `Dockerfile`, `CARGO_BUILD_JOBS=1`) trước khi merge và ghi số đo.
- **Đo tốc độ trước mỗi lần merge (L062):** chạy app qua `examples/mang_xa.py` (giả đường tới database trễ 200 ms), ghi vào báo cáo:
  - Thời gian từ lúc chạy app tới lúc mở được trang đăng nhập. Mức ngày 27/12/2026: 14 giây.
  - Thời gian tải xong của Trang chủ và mọi trang vừa sửa, gồm cả các câu gọi `/api/…` sau khi trang mở, đo lần đầu lúc chưa có gì trong bộ nhớ (L063). Trên 1 giây thì tìm câu hỏi nối tiếp; câu nào không cần kết quả của câu trước thì hỏi cùng lúc (`try_join!`).
  - Kích thước file `.wasm` của bản local. Mức ngày 27/12/2026: 32 MB.
- **Thư viện mới:** chỉ thêm khi cần, bật ít tính năng nhất (`features`), chỉ cho phần dùng (`ssr` hoặc `hydrate`), và đo lại bộ nhớ build.
- **Chạy:** truy vấn database gọn (không đọc cả bảng khi chỉ cần vài dòng, tránh gọi lặp trong vòng lặp), không tải dữ liệu người dùng không cần (cùng ý "chỉ hiện cái người dùng cần").

> 🔒 **CHỐT 5.1 (22/12/2026):** người dùng đồng ý cả mục, gồm 3 điểm Claude tự chọn: "phần code lớn" = thẻ/tính năng mới hoặc thư viện mới; ngưỡng báo trước khi merge = còn dư dưới 2 GB so với 8 GB; ý truy vấn database gọn · `docs/quy-trinh-repo.md`, commit 0c2b0ad

### 5.2 Lấy dữ liệu dạng bảng: nhiều file, nhiều tab (người dùng yêu cầu 26/12/2026)

> 🔒 "Việc nhiều tab áp dụng cho nhiều file nhiều nội dung khác nhau. Không chỉ riêng vật tư. Đây là điều kiện đầu tiên của tất cả file dạng bảng"

Mọi chỗ trong app nhận Google Sheet hoặc file Excel phải:

1. Nhận nhiều file, mỗi file nhiều tab; hiện hết các tab để tick, không bắt làm từng tab.
2. Mỗi tab được đề nghị nội dung theo tiêu đề cột, người dùng chọn lại được (mục 5.3); tab không dùng được thì ghi lý do.
3. Xem trước chung rồi mới đưa vào, một lần cho tất cả. Dòng không đưa vào ghi rõ file, tab, số dòng, lý do. Làm lại không ghi trùng.

Cách gộp (điểm tự chọn): cùng nội dung thì nối dòng; khác nội dung mà có chung cột mã thì ghép theo mã; không có gì chung thì để thành bảng riêng, không ép gộp.

Phần dùng chung (26/12/2026), chỗ mới nhận dữ liệu dạng bảng thì gọi lại, không viết riêng:

- Máy chủ `src/server/nhieu_bang.rs`: `xem` (các tab của nhiều file, nơi dùng đưa vào hàm nhận tab), `doc` (đọc đủ một tab). File Excel, CSV gửi lên `POST /bang/tep` được giữ tạm ở bảng `bang_tam`, `bang_tam_tab` (migration 0069) và có mã `tam:…` dùng như link; chỉ người gửi đọc được, quá 6 giờ thì xóa ở lần gửi file kế tiếp.
- Giao diện `src/components/nhieu_bang.rs`: `ChonNhieuBang` và `NhieuBang::lam_tung_tab` (kết quả hiện ở từng tab).
- Mức (điểm tự chọn): 10 link một lượt, file 10 MB, tab 20.000 dòng, 100 cột, nối tối đa 30 tab.

| Chỗ | Nguồn | Nhiều tab thì |
|---|---|---|
| Vật tư › Từ Google Sheet, Excel | Sheet, Excel, CSV | Gộp theo mã vật tư, xem trước chung, đưa vào một lần |
| Tool › Chuyển đổi dữ liệu | Sheet, Excel, CSV | Mỗi tab một nguồn (tối đa 20), hoặc nối thành một bảng chỉ đọc có cột "Lấy từ" |
| Tool › Tạo mẫu QR, nguồn của form | Sheet, Excel, CSV | Nối thành một bảng. Sheet đọc lại được khi có thay đổi |
| Tool › Đổi ID thiết bị | Sheet, Excel, CSV | Dồn vào bảng đang soạn |
| Dữ liệu chung › + Thêm nhiều file, nhiều tab | Sheet | Mỗi tab một nguồn, cột tự ghép, xem trước rồi lưu. "+ Thêm nguồn" vẫn dùng khi phải tự ghép cột |
| Nguồn của Bảo trì, Lịch tiệc, Năng Lượng, Vật tư, thẻ tự tạo | Sheet | Mỗi tab một nguồn, tự tìm hàng tiêu đề |
| Cài đặt dữ liệu › Thêm thẻ | Sheet, Excel, CSV | Các tab cùng cột gom vào một thẻ, cột tự nhận theo tên ô; dòng đã có thì bỏ qua. Khác cột thì báo, mỗi loại một thẻ |

Chưa làm: xem `docs/viec-con-lai.md`.

### 5.3 Không ép cứng nội dung file của người dùng (người dùng chốt 28/12/2026)

> 🔒 "ĐÂY LÀ LỖI LỚN. NẾU NGƯỜI DÙNG ĐỔI TÊN THÌ FILE KHÔNG HỢP LỆ"
>
> 🔒 "VIỆC THÊM NGUỒN LÀ CÓ KIỂM TRA VÀ CHỌN CỘT HIỂN THỊ NỘI DUNG. KHÔNG ÉP CỨNG BẤT KỲ 1 FILE NỘI DUNG NÀO Ở TRONG CODE"
>
> 🔒 "Lưu ý kiến này vào file để ai khác biết mà viết đúng ngay từ đầu"

Mọi chỗ nhận dữ liệu từ file hoặc Google Sheet phải:

1. Đọc file trước, hiện các cột đang có kèm dữ liệu mẫu, cho người dùng chọn cột nào là nội dung nào.
2. App được điền sẵn cột trùng hoặc gần giống tên. Cột app đoán phải ghi rõ "đoán" để người dùng xem lại.
3. Nhớ cách chọn theo từng nguồn; sửa lại được ở màn Sửa nguồn.
4. Cột đã chọn bị đổi tên hoặc mất: dừng, không ghi gì, báo tên nội dung cần chọn lại. Không coi là ô trống, vì sẽ xóa dữ liệu trong app.
5. Không sửa tiêu đề, không thêm cột trong file của người dùng.

6. So tên cột, tên tab, ID, mã: không phân biệt hoa thường, bỏ khoảng trắng thừa và ký tự ẩn (người dùng 28/12/2026: "không phân biệt in hoa, in thường, xóa khoảng trằng thừa trong code, cột id luôn ép cứng 1 kiểu nên không thể nào nhận diện file được"). Tên cột: `norm_header`. ID, mã: `import::text::khoa_id`, tìm ID đang có trong app: `SoId` hoặc `BangMa::nay`.
7. Nhận ID viết kiểu nào cũng được (dấu cách, gạch chéo, chữ có dấu, một ký tự). Đường dẫn có ID dùng `api::export::link_thiet_bi`.

8. App có tính toán mà file không có cột đó: không từ chối file. Hỏi người dùng chọn "Tính trên app" hoặc "Bỏ qua" (người dùng 28/12/2026: "1 tạo thêm cột trên app để tính toán, 2 bỏ qua phần tính toán này. áp dụng cho toàn app"). Bỏ qua thì phần đó ẩn đi, không hiện số 0.
9. Bộ lọc đúng chữ trong file (người dùng 28/12/2026: "bộ lọc tôi muốn lọc đúng tên trong file"; "ví dụ file tôi ghi là bộ phận. thì bộ lọc cũng phải ghi là bộ phận"). Các mục để lọc là giá trị có trong file; nhãn bộ lọc và đầu cột trong bảng là tên cột trong file: `giao_dien::ten_cot`, `giao_dien::tat_ca`.
10. Đầu cột trong bảng, nhãn ô nhập, nhãn trang chi tiết, đầu cột file tải về: ghi theo tên cột trong file (người dùng 28/12/2026: "ảnh minh họa luôn luôn không được cố định tên từng cột"). Dùng `giao_dien::cot_tb`, `cot_vt`, `cot_hs`, `cot_hd`, `dau_tai_ve`.
11. Tool nhận file một lần (Đổi ID, Đưa dữ liệu vào Vật tư) cũng phải cho chọn cột, không khóa tab vì tên cột.

Không được:

- So tên cột viết trong code rồi từ chối file ("Thiếu cột: …").
- Đọc theo vị trí cột viết trong code (C là ngày, D là giờ).
- Viết cứng nhóm, loại, bộ phận, đầu mã. Danh sách để chọn và để lọc lấy từ dữ liệu, gõ thêm cái mới được.

Code dùng lại, không viết riêng: `src/server/ghep_cot.rs` (loại nguồn mới khai nội dung cần ở `cot_can`; nơi đọc Sheet gọi `ap_nguon` ngay sau khi đọc), `src/components/ui/ghep_cot.rs` (bảng chọn cột), `src/components/ui/o_chon_go.rs` (ô vừa chọn vừa gõ).

Kiểm trước khi merge: đổi tên mọi cột trong file thử, thêm nguồn vẫn được; thêm xong đổi tên một cột nữa, app dừng và báo đúng tên.

### 5.4 So với mục chốt trước khi viết và trước khi merge (29/12/2026, L073)

> 🔒 **NGƯỜI DÙNG YÊU CẦU PHẢI LÀM ĐÚNG NHƯ THẾ NÀY (30/12/2026):** "Tool nào chưa hoàn thiện sửa tool đó. Không viết tràn lan qua chỗ khác. Sửa đúng chỗ cần sửa"; "Tại sao tự ý làm. Câu tôi yêu cầu trước khi viết code đâu."
>
> 1. **Trước dòng code đầu tiên:** đọc mục chốt của đúng tool đang sửa, chép câu yêu cầu của người dùng vào Sổ yêu cầu (`viec-con-lai.md`), ghi ra các file sẽ sửa.
> 2. **Mỗi thay đổi phải chỉ ra được câu yêu cầu của người dùng.** Không chỉ ra được thì không viết.
> 3. **Thấy chỗ khác cũng có lỗi giống vậy thì báo, không sửa.** Người dùng đồng ý mới sửa.
> 4. **Trước khi commit:** đọc `git diff --stat`, file nào ngoài tool đang sửa thì phải có lý do bằng câu của người dùng, không có thì trả lại như cũ.
> 5. **Một luật chỉ viết ở một chỗ** ("Code không nằm rải rác nhiều thư mục. Sai chỗ nào sửa chỗ đó", 30/12/2026): sửa ngay trong file đang sai; nơi khác cần thì gọi hàm đó, không chép số hay luật sang thư mục khác.

Trước khi viết code: đọc các dòng "chốt" của phần sắp làm trong `docs/giao-dien/` và các quy tắc áp mọi trang dưới đây. Trước khi merge: so lại từng dòng. Muốn làm khác mục chốt thì hỏi người dùng trước, kể cả khi đang sửa lỗi.

| Quy tắc áp mọi trang | Ghi ở |
|---|---|
| App chỉ đọc database; Google Sheet chỉ mở khi kiểm tra, đồng bộ, ghi | `quan-tri.md`, Nguồn dữ liệu |
| Chỗ nào có nút đồng bộ: "Kiểm tra dữ liệu" đứng trước; "Đồng bộ app", "Đồng bộ sheet" mờ tới khi thấy có nội dung mới | `task-ccdc-cai-dat.md` |
| Nút Lưu ở form sửa chỉ sáng khi có thay đổi (`components/ui::da_doi`) | `task-ccdc-cai-dat.md` |
| Ô lọc chỉ hiện giá trị còn dữ liệu theo các ô khác, mọi chiều | `tong-quan.md` |
| Trang có bảng: cố định khối đầu trang (`dau-co-dinh`) và hàng tiêu đề cột (`bang-cuon`) | `tong-quan.md` |
| Bảng dài thu gọn sẵn, có Ẩn ▴ / Hiện ▾ | `task-ccdc-cai-dat.md` |
| Không thêm cột, thêm tab vào Google Sheet; không ép cứng tên cột | `sua-chua.md`, mục 5.3 |
| Ở tool đang làm: nút đang mờ thì ngay cạnh phải có câu ngắn nói vì sao và lối tới chỗ sửa; dòng lỗi không khóa các dòng đúng; dữ liệu bị bỏ qua phải liệt kê được kèm lý do. Thử bằng dữ liệu có lỗi (trống, trùng, chữ ghi chú, chọn nhầm cột) **trước khi** báo xong (người dùng, 30/12/2026: "sao không làm ngay từ đầu đi. đợi lỗi rồi mới làm", L076) | mục này |
| Ô, thẻ tô màu theo nội dung | `tieu-chuan-thiet-ke.md` |

## 6. Cách viết hướng dẫn trong docs (bắt buộc)

- Mỗi bước ghi rõ **vào từ đâu, bấm vào đâu, chọn gì** (vị trí trên màn hình, tên nút), như mục 2.1.
- Nếu màn hình người dùng khác hướng dẫn, người dùng gửi ảnh chụp; hướng dẫn được sửa lại theo ảnh và ghi vào docs.
- **Code/lệnh để chép:**
  - Một khối chép **một lần** (dán cả khối rồi chạy, ví dụ nội dung một đoạn file cấu hình) → để chung **một ô**.
  - Nhiều lệnh chạy **lần lượt** → **mỗi lệnh một ô riêng**, đánh số **Lệnh 1, Lệnh 2…** theo thứ tự làm, ghi ngắn lệnh đó để làm gì và kết quả đúng trông thế nào.
  - Ghi rõ chạy ở đâu (PowerShell, thư mục nào) trước lệnh đầu tiên.
  - Mọi lệnh `git` chạy khi dòng nhắc là `PS E:\technical-dev>`. Chạy ở chỗ khác sẽ báo `fatal: not a git repository` (lỗi L002).
- **Thư mục (thói quen của người dùng, mặc định):** thư mục đã có thì dùng luôn, không tạo thêm thư mục con trùng tên. Đã đứng trong thư mục chính thì `git clone <địa chỉ> .` (dấu chấm); chưa có thư mục thì `git clone <địa chỉ> <đường dẫn đầy đủ>`.

## 7. Cách làm việc với người dùng (người dùng yêu cầu 21/12/2026)

- Nguyên văn: "Có thông tin rồi thì làm, trước khi làm đọc file lại. Không nhắc nữa."
- Việc đã có thông tin (quy tắc, lựa chọn đã chốt trong docs): **làm luôn, không hỏi lại**, rồi báo kết quả.
- **Bảng và biểu đồ dài mới viết phải có nút Ẩn ▴ / Hiện ▾** (`src/components/ui/nut_an_hien.rs`), mở trang thì thu gọn (người dùng 21/12/2026: "dạng bảng đều thu gọn hết"; nhắc lại 23/12/2026 vì Năng Lượng bị thiếu).
- **Trước khi làm, đọc lại file liên quan** (docs, file task, bảng chọn) để làm đúng nội dung mới nhất.
- Không nhắc lại câu hỏi người dùng chưa trả lời. Chỉ hỏi khi thật sự thiếu thông tin; gom thành một câu ngắn, có sẵn đề xuất.
- Xưng hô: người dùng là anh, Claude xưng em.

### 7.1. Chia việc cho 5 tác nhân (người dùng yêu cầu 25/12/2026, cho việc đang làm)

- Nguyên văn: "chia cho 4 tác nhận ai thực hiện công việc. 1 nhận thông tin, 2 viết nội dung, 3 kiểm tra, 4 là chạy thử" và "tác nhân số 5, chuyển ghi, cập nhật nội dung thay đổi, chốt vào file md".
- Vai: **1** nhận thông tin · **2** viết nội dung · **3** kiểm tra · **4** chạy thử · **5** ghi nội dung thay đổi và nội dung chốt vào file `.md`.
- Thứ tự (điểm tự chọn): 1 → 2 → 3 → 4; bước 3 hoặc 4 thấy lỗi thì quay lại 2. Tác nhân 5 ghi sau mỗi lần có thay đổi hoặc người dùng chốt.
- Người dùng chưa nói áp dụng cho mọi việc về sau.

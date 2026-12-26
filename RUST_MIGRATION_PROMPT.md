# PROMPT CHUYỂN ĐỔI TOÀN BỘ CATCURSOR (PURRSOR) SANG RUST THUẦN

> **Cách dùng:** Gửi toàn bộ file này cùng repository (giữ nguyên thư mục `ui/` và `src-tauri/`) cho AI coding agent nhận dự án.

---

## VAI TRÒ & MỤC TIÊU

Bạn là **Senior Systems / Rust Engineer** chuyên về Win32 API và đồ hoạ 2D/3D phần mềm.

Nhiệm vụ của bạn là **chuyển đổi 100% ứng dụng desktop CatCursor (Purrsor) từ Tauri v2 (JS/HTML/WebView2) sang Rust thuần hoàn toàn** trong thư mục mới `rust-native/`.

### QUYẾT ĐỊNH KIẾN TRÚC BẮT BUỘC (KHÔNG ĐƯỢC THAY ĐỔI)
1. **KHÔNG dùng HTML / CSS / JavaScript / WebView2 / Electron / Tauri** cho bản `rust-native/`.
2. **KHÔNG dùng `wgpu` / OpenGL / Vulkan / DX12** (tránh tốn 35–75 MB RAM driver GPU cho sprite nhỏ ~240×240 px).
3. **Stack bắt buộc:**
   - OS / Window / Hook / Tray / Settings: **`windows-sys = "0.61"`** (Win32 native).
   - Overlay: 1 cửa sổ nhỏ động vừa khít quanh thú (`WS_EX_LAYERED | WS_EX_TRANSPARENT | WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE`), cập nhật bằng **`UpdateLayeredWindow`**.
   - Rendering CPU: **`tiny-skia = "0.11"`** (vẽ anti-aliased lên `Pixmap` RGBA premultiplied, **nhớ đảo kênh `R <-> B` sang BGRA premultiplied** và dùng `biHeight = -(h as i32)` top-down cho Win32 `BITMAPINFO`).
   - Âm thanh: **`rodio` (hoặc `cpal` + `symphonia`)** — **CHỈ bật decoder MP3**, tách file MP3 thật khỏi base64, **lazy-decode theo đúng loài đang chọn** (đổi loài phải dừng & giải phóng loop/buffer cũ).
   - Config: **`serde` + `serde_json`**, dùng chung đường dẫn & schema JSON với bản Tauri: `%APPDATA%\com.catcursor.desktop\settings.json`.
   - Giao diện Cài đặt: Win32 native dialog (`CreateWindowExW` + controls chuẩn) — **chỉ tạo khi người dùng mở, `DestroyWindow` hẳn khi đóng** (0 MB RAM lúc chạy nền).
4. **Hồ sơ release:** `opt-level = "s"`, `lto = true`, `codegen-units = 1`, `panic = "abort"`, `strip = true`.
5. **Mục tiêu hiệu năng (NFR):**
   - RAM khi active: **≤ 15–20 MB**
   - RAM khi ngủ / đứng yên: **≤ 10–15 MB**
   - CPU khi đứng yên / ngủ: **≈ 0%** (adaptive FPS: `60` khi active/di chuyển/click/lăn/lắc, `24–30` khi idle/sit, `10–15` khi sleep, `0` khi `enabled = false`)
   - Khởi động: **< 200 ms**
   - Không phụ thuộc WebView2 hay runtime ngoài (Windows 10/11 x64).

---

## NGUỒN ĐỐI CHIẾU CHUẨN (GOLDEN REFERENCE) — BẮT BUỘC TUÂN THỦ

- **Thư mục `ui/` (`cat-cursor.js`, `overlay.html`, `settings.html`) và `src-tauri/` (`Cargo.toml`, `src/main.rs`, `src/mouse_hook.rs`, `tauri.conf.json`) LÀ ĐỐI CHIẾU CHUẨN (SOURCE OF TRUTH) 100%.**
- **TUYỆT ĐỐI KHÔNG xoá hay phá hỏng `ui/` và `src-tauri/`** trong suốt quá trình di chuyển. Mọi công thức, hằng số, kích thước, màu sắc, góc chiếu (`elev: 22°`), animation clip, logic điều khiển, sự kiện chuột/phím, âm thanh và schema cấu hình phải **đọc trực tiếp và ánh xạ 1:1** từ bản Tauri đó sang `rust-native/`.
- Trong mã nguồn Rust, ghi chú ngắn (comment) rõ module/hàm gốc tương ứng bên `cat-cursor.js` / `src-tauri/` để dễ kiểm chứng & bảo trì.

### CÁC QUY TẮC SẢN PHẨM ĐÃ CHỐT (KHÔNG ĐƯỢC LÀM SAI)
1. **Luôn giữ nguyên mũi tên chuột Windows gốc** (không ẩn con trỏ hệ thống).
2. **Overlay chỉ có con thú** — không có menu/nút nổi trên màn hình.
3. **KHÔNG meow khi double-click chuột trái.** **Chỉ 3 phím âm lượng** mới kêu meow:
   - `VK_VOLUME_UP (0xAF)` → `meow(1.0)` (to, có `!` như `MEOW!`).
   - `VK_VOLUME_DOWN (0xAE)` / `VK_VOLUME_MUTE (0xAD)` → `meow(0.0)` (nhỏ, không `!` như `MEOW`).
4. **Đủ 11 nhóm tương tác:**
   - `Move` (đi/chạy bám chuột), `Left click` (chân trái), `Right click` (chân phải), `Middle click` (2 chân), `Drag yarn` (giữ chuột trái kéo > 10px → `grab()` / thả → `drop()`), `Load` (con trỏ Windows quay `IDC_WAIT`/`IDC_APPSTARTING` → ngồi hiện spinner), `Scroll` (`WM_MOUSEWHEEL`/`WM_MOUSEHWHEEL` → lăn 360°), `Volume` (phím âm lượng → meow to/nhỏ), `Shake gently` (xoay 360° gừ gừ + tim), `Shake hard` (xoay ngã chóng mặt + sao), `Rest` (đứng → ngồi → nằm ngủ + `Zzz`).
5. **Đủ 7 thú / màu lông:** `black`, `orange`, `dog`, `pug`, `dachshund`, `hamster`, `rabbit`.
6. **Hook an toàn, riêng tư, không giật chuột:**
   - `WH_MOUSE_LL` ghi `Atomic` / `thread_local!`, tuyệt đối không lock `Mutex` trong callback hook; gộp move tối đa ~125Hz.
   - `WH_KEYBOARD_LL` chỉ kiểm tra `0xAD/0xAE/0xAF`, gọi ngay `CallNextHookEx`, không đọc/lưu phím gõ khác.
7. **Không ép `requireAdministrator` cứng vào manifest** (sẽ làm hỏng autostart qua Registry và luôn bật UAC). Ghi rõ giới hạn UIPI với game/app chạy Admin trong tài liệu người dùng.
8. **Hỗ trợ cờ `--hidden`** khi tự khởi động cùng Windows (chỉ hiện thú, không mở cửa sổ Cài đặt).
9. **Khả năng tương thích `settings.json`:** `#[serde(rename_all = "camelCase", default)]` với đủ field:
   `enabled`, `coat`, `size`, `sitAfter`, `sleepAfter`, `follow`, `clicks`, `dragStretch`, `systemLoading`, `volumeMeow`, `scrollRoll`, `shake`, `idleSleep`, `sound`, `volume`, `autostart`.

---

## BẢNG ÁNH XẠ CHUẨN (TAURI v1.0 → RUST THUẦN)

| Nguồn chuẩn (Tauri / JS)                              | Đích mới (`rust-native/`)                                 | Ghi chú                                                                                                               |
| ----------------------------------------------------- | --------------------------------------------------------- | --------------------------------------------------------------------------------------------------------------------- |
| `src-tauri/src/mouse_hook.rs`                         | `src/input_hook.rs`                                       | Bỏ `tauri::AppHandle/Emitter`, thay bằng `mpsc` + `PostMessageW` đánh thức vòng lặp render.                           |
| `src-tauri/src/main.rs` (Settings/JSON/Autostart)     | `src/config.rs`                                           | Lưu cùng `%APPDATA%\com.catcursor.desktop\settings.json`; autostart qua Win32 Registry `HKCU\...\Run` kèm `--hidden`. |
| `src-tauri/src/main.rs` (Tray)                        | `src/tray_ui.rs`                                          | `Shell_NotifyIconW` + PopupMenu: *Mở cài đặt*, *Hiện / Ẩn thú*, *Thoát*.                                              |
| `ui/settings.html`                                    | `src/settings_ui.rs`                                      | Win32 native dialog; tạo khi mở, `DestroyWindow` khi đóng.                                                            |
| `ui/overlay.html`                                     | `src/overlay_win.rs`                                      | Cửa sổ `WS_EX_LAYERED` nhỏ bám quanh thú, Per-Monitor DPI v2, `UpdateLayeredWindow`.                                  |
| `CatPose` trong `ui/cat-cursor.js`                    | `src/engine/pose.rs`                                      | `rest`, `make`, `merge`, `lerp`, `wrap`.                                                                              |
| Toán 3D & IK (`YV`, `fA`, `aq`)                       | `src/engine/math3d.rs`                                    | Vector, cross/dot/bezier/rotate, orthographic `elev=22°`, 2-bone IK, tail ground clamp.                               |
| SDF/Metaball (`kA`, `zA`, `_q`, `Pq`, `bA`)           | `src/engine/sdf.rs`                                       | Ellipsoid→2D ellipse, SDF grid, box blur, smooth-min union, marching squares.                                         |
| `CatRig` (draw/stripes/eyes/mouth/spinner/rim/shadow) | `src/engine/rig.rs`                                       | Vẽ bằng `tiny-skia` (`PathBuilder`, `FillRule`, `Mask`/`clip`, `Transform`).                                          |
| `yV`, `qV`, `AV`, `LETTERS`                           | `src/engine/fx.rs`                                        | Bong bóng chữ viết tay (`MEOW!`/`WOOF!`/`ARF!`/`SQUEAK!`/`THUMP!`), `Zzz`, hearts, stars, purr, impact.               |
| `CatClips` (mèo + công cụ `seq`/`over`/...)           | `src/engine/clips_cat.rs`                                 | Đủ 16 clip của mèo.                                                                                                   |
| Species `dog`/`pug`/`dachshund`, `hamster`, `rabbit`  | `src/engine/species/*.rs` + `src/engine/clips_animals.rs` | Custom skull/ears/paint/pose/face + override clip từng loài.                                                          |
| `CatController` (`Wq`, `YV`, spring, footstep)        | `src/engine/controller.rs`                                | Shake detector, Hermite blend, spring inertia, foot planting, drag/loading/scroll/meow.                               |
| `var JV` (43 MP3 base64) + `sound` driver             | `assets/audio/*.mp3` + `src/audio.rs`                     | Tách file MP3 thật, lazy decode theo loài, loops (`roll`/`purr`/`sleep`/species loops), `volume` 0–1.                 |

---

## QUY TRÌNH KIỂM TRA BẮT BUỘC SAU MỖI CHẶNG (VERIFICATION GATE)

**CẤM chuyển sang chặng kế tiếp nếu chưa hoàn thành đầy đủ cổng kiểm tra của chặng hiện tại:**

1. Chạy và sửa sạch lỗi thật sự (không bỏ qua bằng `#[allow(...)]` che lỗi logic, không `unwrap()` bừa trên dữ liệu/OS call):
   - `cargo check --all-targets`
   - `cargo test`
   - `cargo clippy --all-targets` (kiểm tra cảnh báo thật về UB, logic, borrow, unused/dead code quan trọng)
   - `cargo build --release` (từ Chặng 1 trở đi)
2. Kiểm tra đối chiếu trực tiếp với bản Tauri gốc (`ui/` + `src-tauri/`):
   - Có thiếu hành vi/hằng số/trường hợp biên nào không?
   - Kết quả toán học/hình ảnh/âm thanh có khớp chuẩn không?
3. Kiểm tra runtime thực tế (hoặc báo rõ mục nào cần người dùng kiểm tra trực tiếp trên desktop Windows nếu môi trường không có GUI).
4. In báo cáo ngắn gọn cuối mỗi chặng theo mẫu:
   - **Đã làm:** danh sách file tạo/sửa.
   - **Đã kiểm tra:** kết quả `check/test/clippy/build`, sai số đối chiếu Tauri, RAM/CPU (nếu đo được).
   - **Lỗi đã phát hiện & đã sửa:** ghi rõ từng lỗi thật.
   - **Chưa xong / cần người dùng xác nhận:** nếu có.
   - Sau đó **mới tự động tiếp tục chặng tiếp theo** (nếu không còn blocker).

---

## KẾ HOẠCH THỰC HIỆN ĐẦY ĐỦ (6 CHẶNG)

### CHẶNG 0 — Chuẩn bị tài nguyên & Bộ kiểm chứng từ bản Tauri gốc
**Mục tiêu:** Đảm bảo có dữ liệu chuẩn để port và đối chiếu không sai lệch.
1. Kiểm tra lại toàn bộ `ui/cat-cursor.js`, `ui/overlay.html`, `ui/settings.html`, `src-tauri/src/main.rs`, `src-tauri/src/mouse_hook.rs`.
2. **Tách 43 file MP3** từ `var JV` trong `ui/cat-cursor.js` (bản đầy đủ còn chuỗi base64) ra `rust-native/assets/audio/<name>.mp3`. Nếu phát hiện `var JV` trong repo đang để rỗng `""`, **dừng lại báo rõ** cho người dùng biết để cung cấp file `cat-cursor.js` đầy đủ.
3. Tạo script kiểm chứng nhỏ (ví dụ `tools/dump_oracle.mjs` — chỉ dùng tạm trong lúc dev, không đi kèm app release) chạy `CatPose`, `CatClips`, `CatRig.solve` từ `ui/cat-cursor.js` để xuất file JSON mẫu (`tests/oracle/*.json`) gồm:
   - Toạ độ khớp xương (`pelvis`, `chest`, `head`, `legFL..BR`, `tail`, `earL/R`) cho cả 7 loài ở các clip chính (`idle`, `walk`, `run`, `sit`, `sleep`, `stretch`, `pawLeft`, `meow`, `roll`, `spinFall`, `purr360`, `loading`).
   - Dữ liệu `JV.loops` và `JV.voices` để ánh xạ chính xác vào `audio.rs`.
4. Kiểm tra và ghi chú rõ bản quyền/credit nguồn `cat-cursor.js` nếu phát hiện trong header.

**Cổng kiểm tra Chặng 0:**
- Đủ file JSON oracle & xác minh JSON đọc được hợp lệ.
- Xác nhận đủ 43 file `.mp3` hợp lệ (header MP3/ID3, kích thước > 0) **hoặc** ghi nhận rõ nếu repo thiếu base64.
- Xác nhận **không chỉnh sửa** `ui/` và `src-tauri/`.

---

### CHẶNG 1 — Bộ khung `rust-native/`, Overlay động nhỏ, Hook chuột/phím & Config
**Mục tiêu:** Có file `.exe` thuần Rust siêu nhẹ chạy thật trên desktop, chưa cần vẽ mèo đầy đủ.
1. Tạo `rust-native/Cargo.toml`, `rust-native/build.rs` (manifest Per-Monitor DPI v2 + icon), và khung module `src/`.
2. **`src/config.rs`**: Ánh xạ 1:1 `Settings` từ `src-tauri/src/main.rs` (cùng đường dẫn `%APPDATA%\com.catcursor.desktop\settings.json`, đọc/ghi an toàn, chịu được field cũ/thiếu, clamp `size` `[0.25, 4.0]`, `volume` `[0.0, 1.0]`, `sitAfter`/`sleepAfter >= 0`), quản lý autostart Registry `HKCU\Software\Microsoft\Windows\CurrentVersion\Run` với cờ `--hidden`.
3. **`src/input_hook.rs`**: Port 1:1 `src-tauri/src/mouse_hook.rs` (`WH_MOUSE_LL`, `WH_KEYBOARD_LL` chỉ lọc `0xAD/0xAE/0xAF`, `GetCursorInfo` mỗi 150ms cho `IDC_WAIT`/`IDC_APPSTARTING`, drag > 10px, move gộp ~125Hz bằng `Atomic` + `thread_local!`). Không có double-click meow!
4. **`src/overlay_win.rs`**: Cửa sổ `WS_EX_LAYERED | WS_EX_TRANSPARENT | WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE` **kích thước nhỏ (240×240 px)** di chuyển bám theo vị trí mục tiêu, chuyển buffer RGBA premultiplied của `tiny-skia` → BGRA premultiplied top-down cho `UpdateLayeredWindow`. Hỗ trợ đa màn hình khác DPI (lấy DPI của màn chứa thú để scale đúng).
5. **`src/main.rs`**: Single-instance Named Mutex (`Local\CatCursorDesktopSingleton`), message loop Win32, xử lý `WM_QUIT` / cleanup hook an toàn khi thoát.
6. Vẽ tạm 1 chấm tròn vàng có viền trắng bằng `tiny-skia` bám theo con trỏ chuột.

**Cổng kiểm tra Chặng 1:**
- `cargo check --all-targets`, `cargo test` (unit test `config.rs`: roundtrip JSON, unknown field cũ như `doubleClickMeow`, clamp), `cargo clippy --all-targets`, `cargo build --release`.
- Kiểm tra file `.exe` nhỏ, chạy độc lập không cần WebView2.
- Xác minh không rò rỉ handle/hook khi thoát, click xuyên qua 100%, không lỗi chuyển đổi RGBA→BGRA (màu vàng đúng không bị thành xanh dương!).
- Xác minh không mở trùng 2 instance cùng lúc.

---

### CHẶNG 2 — Engine lõi (`pose`, `math3d`, `sdf`, `rig`, `clips_cat`, `controller`) cho Mèo (`black` & `orange`)
**Mục tiêu:** Mèo đen và mèo cam chạy mượt, giống bản gốc Tauri, đủ 11 tương tác.
1. Port `src/engine/pose.rs` từ `CatPose`.
2. Port `src/engine/math3d.rs` (phép chiếu `elev: 22°`, `aq` root transform, `YV` 2-bone IK, `fA` giải toàn bộ xương + đuôi chạm đất + tai mèo).
3. Port `src/engine/sdf.rs` (tối ưu tái sử dụng buffer — **không cấp phát `Vec` mới mỗi frame**; projection ellipse 48 hướng, SDF grid, box blur `_q`, smooth-min union, marching squares `Pq`).
4. Port `src/engine/rig.rs` cho `cat` (`black`, `orange`): bóng đổ nhiều lớp, viền sticker, fill lông, sọc cam (`sV`/`Tq`), decal mắt (mở/chớp/cười/chóng mặt), miệng/răng/lưỡi, spinner loading trên trán, rim highlight (`zq`).
5. Port `src/engine/clips_cat.rs` (đủ 16 clip gốc của mèo + công cụ `seq`/`bump`/`win`/`ss`/`mix`/…).
6. Port `src/engine/controller.rs` (`Wq` shake detector, gait phase matcher, Hermite pose blender, spring inertia, footstep planter, click chaining, drag stretch, loading, scroll roll, shake soft/hard, idle→sit→sleep).
7. Tích hợp vòng lặp Adaptive FPS (`60` active, `24–30` idle/sit, `10–15` sleep, `0` disabled) và khung cửa sổ `overlay_win` tự dịch chuyển theo toạ độ thực của thú (clamped trong virtual screen).

**Cổng kiểm tra Chặng 2:**
- `cargo test`: viết **oracle parity test** so sánh output `solve()` của Rust với file JSON từ Chặng 0 (sai số các khớp xương `< 0.05`). Test thêm `Shake` detector (lắc nhẹ vs lắc mạnh) và state machine (double-click trái KHÔNG vào `meow`, drag > 10px vào `stretch`, `VolumeUp`/`Down` vào `meow`).
- `cargo check --all-targets`, `cargo clippy --all-targets`, `cargo build --release`.
- Kiểm tra cấp phát bộ nhớ ổn định (không tăng RAM dần theo thời gian khi chạy vòng lặp render 1000 frame trong test/benchmark).
- Kiểm tra thực tế: mèo đen & cam hiển thị sạch viền, sọc cam đúng vị trí, mắt/miệng/spinner đúng chiều, cả 11 tương tác hoạt động đúng.

---

### CHẶNG 3 — FX, Âm thanh lazy-load, System Tray & Cửa sổ Cài đặt Win32 Native
**Mục tiêu:** Đạt ngang 100% tính năng bản Tauri v1.0 cho mèo đen/cam, RAM ≤ 15 MB.
1. **`src/engine/fx.rs`**: Port `yV`, `qV`, `AV`, `cV`, `LETTERS` — bong bóng comic `MEOW!` / `MEOW` (nét rung boil theo frame), `Zzz`, hearts, dizzy stars, purr waves, impact lines (cả lớp `back` và `front`).
   - Tự động mở rộng/thu gọn khung `overlay_win` để **không bị cắt** bong bóng `MEOW!`, `Zzz`, hearts, stars ở mép cửa sổ (đặc biệt khi mèo ở gần mép màn hình).
2. **`src/audio.rs`**: Port logic `sound` trong `ui/cat-cursor.js`:
   - Đọc/decode MP3 lazy theo đúng loài đang chọn (`rodio` + `symphonia` MP3 only).
   - Giữ đủ `JV.loops` (`roll`, `purr`, `sleep`, …) và `JV.voices` + pitch rate (`orange: 0.88`, `black: 1.06`, khác: `1.0`).
   - Xử lý cooldown/gap chống spam (`meow`, `pat`/`pats`, `rub`/`drop`, `fall`, `sleep` loop tối đa 14s rồi fade out).
   - Khi `sound = false`, `enabled = false`, hoặc đổi loài (`swap()`): dừng và giải phóng loop cũ sạch sẽ.
   - Hỗ trợ `set_volume(0.0..=1.0)` ngay lập tức.
   - **Chống treo/crash khi máy không có loa/thiết bị âm thanh** (graceful fallback).
3. **`src/tray_ui.rs`**: `Shell_NotifyIconW`, tooltip `"CatCursor"`, click trái mở Settings, click phải hiện menu: *Mở cài đặt*, *Hiện / Ẩn thú* (gọi lại `ShowWindow` + `HWND_TOPMOST` khi bật), *Thoát*.
4. **`src/settings_ui.rs`**: Cửa sổ Win32 native gọn đẹp (~440×680 logical px, scale theo DPI), đủ control y hệt `ui/settings.html` (chọn 7 loài, bật/tắt thú, size, sitAfter, sleepAfter, 10 công tắc tương tác/hệ thống, sound + volume %, nút thử nhanh 11 động tác gồm cả `Loading`, nút ẩn/thoát). **Đóng cửa sổ phải gọi `DestroyWindow`**, không chỉ `ShowWindow(SW_HIDE)`.

**Cổng kiểm tra Chặng 3:**
- `cargo check --all-targets`, `cargo test` (test chọn clip âm thanh/loop/pitch/cooldown/fade không cần thiết bị loa), `cargo clippy --all-targets`, `cargo build --release`.
- Kiểm tra RAM: trước khi mở Settings, sau khi mở Settings, và **sau khi đóng Settings** (phải trả RAM về mức nền ≤ 15 MB!).
- Kiểm tra CPU khi ngủ (`sleep`): ≈ 0%.
- Kiểm tra không cắt bong bóng `MEOW!`, `Zzz`, tim, sao trên cả 4 cạnh màn hình.
- Kiểm tra đầy đủ khay hệ thống, autostart `--hidden`, và nút Thoát dọn sạch tray icon (`NIM_DELETE`) + hooks.

---

### CHẶNG 4 — Port 5 loài còn lại (`dog`, `pug`, `dachshund`, `hamster`, `rabbit`)
**Mục tiêu:** Đủ 7/7 loài giống bản Tauri gốc cả hình ảnh, clip lẫn âm thanh.
1. Port `src/engine/species/dog.rs` (`dog`, `pug`, `dachshund` — `dA`, tai rủ, mõm/hàm/lưỡi, mặt nạ pug, vớ/đốm dachshund, đuôi xoắn, chữ `F/A/R`).
2. Port `src/engine/species/hamster.rs` (`aq` — má phồng, tai tròn, bụng kem, chân hồng, chữ `S/Q/U/A/K`).
3. Port `src/engine/species/rabbit.rs` (`eq` — tai dài rủ/dựng, mặt bụng sáng, đuôi bông, chữ `T/H/U/M/P`).
4. Port `src/engine/clips_animals.rs` (toàn bộ override trong `CatClips.own.dog`, `pug`, `dachshund`, `hamster`, `rabbit` + override `scream` & `stretchAt`).
5. Đảm bảo `fx.rs` dùng đúng từ cho từng loài (`MEOW`, `WOOF`, `ARF`, `SQUEAK`, `THUMP`).
6. Đảm bảo `audio.rs` tự đổi bộ giọng khi chuyển loài và giải phóng buffer của loài cũ.

**Cổng kiểm tra Chặng 4:**
- `cargo test`: mở rộng **oracle parity test** cho **cả 7 loài** (sai số khớp xương `< 0.05` so với JSON Chặng 0) + kiểm tra `LETTERS` chứa đủ chữ cái cho cả 5 từ.
- `cargo check --all-targets`, `cargo clippy --all-targets`, `cargo build --release`.
- Kiểm tra stress test: chuyển qua lại giữa 7 loài 50 lần liên tục → không panic, không kẹt âm thanh loop cũ, không tăng RAM tích luỹ.
- Đối chiếu hình ảnh thực tế từng loài với bản Tauri gốc (Golden Reference).

---

### CHẶNG 5 — Đóng gói, Tối ưu cuối, Kiểm thử biên & Tài liệu phát hành
**Mục tiêu:** Sản phẩm hoàn chỉnh sẵn sàng gửi người dùng Windows.
1. Kiểm tra lại toàn bộ error handling: không còn `unwrap()`/`expect()` nguy hiểm trên Win32/IO/Audio calls; kiểm tra `unsafe` blocks có comment an toàn ngắn gọn.
2. Cấu hình đóng gói phát hành (file portable `.exe` duy nhất hoặc bộ cài NSIS cho `rust-native`), kiểm tra dung lượng binary cuối.
3. Cập nhật `README.md` và `docs/USER_GUIDE.md` (cách dùng, phím âm lượng, cách xử lý SmartScreen/Antivirus/UIPI với game Admin, cách build `rust-native`, cách dọn cấu hình `%APPDATA%\com.catcursor.desktop`).
4. Chạy bộ QA cuối cùng so sánh **trực tiếp với bản Tauri v1.0**:
   - Đủ 7/7 loài, 11/11 tương tác, 43/43 clip âm thanh (nếu có MP3 gốc).
   - RAM active, RAM sleep, CPU sleep, thời gian khởi động, dung lượng file `.exe`/installer.
   - Độc lập 100% (không mở WebView2 process nào trong Task Manager!).
   - Cả 1 màn hình và đa màn hình (khác DPI nếu có môi trường test).
5. **Chỉ sau khi người dùng xác nhận nghiệm thu bản `rust-native/`**, mới đề xuất lưu trữ hoặc gỡ bỏ `ui/` + `src-tauri/`.

**Cổng kiểm tra Chặng 5 (Nghiệm thu cuối):**
- `cargo test --release`, `cargo clippy --all-targets`, `cargo build --release` sạch sẽ 0 lỗi.
- Báo cáo bảng so sánh thực tế **Tauri v1.0 vs Rust thuần** (RAM, CPU, dung lượng, startup time).
- Liệt kê rõ các giới hạn còn lại (nếu có, ví dụ UIPI hoặc kiểm thử trên Win10 sạch).

---

## BẮT ĐẦU

Hãy bắt đầu ngay từ **Chặng 0**, đọc kỹ mã nguồn chuẩn trong `ui/` và `src-tauri/`, rồi thực hiện lần lượt từng chặng. Sau mỗi chặng **bắt buộc** chạy cổng kiểm tra đầy đủ, sửa mọi lỗi thật sự, in báo cáo ngắn gọn theo mẫu rồi mới chuyển sang chặng kế tiếp.
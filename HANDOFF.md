# HANDOFF.md — CatCursor Desktop (Purrsor)

> **Tài liệu bàn giao dự án tổng hợp** — bao gồm hiện trạng, yêu cầu (Requirements), kiến trúc hiện tại, đánh giá chuyển đổi bỏ JS/HTML, kế hoạch di chuyển sang Rust thuần siêu nhẹ, vấn đề tồn đọng và hướng dẫn sử dụng/build.
> **Nền tảng mục tiêu:** Windows 10 / 11 (x64)
> **Cập nhật lần cuối:** 2026-12-26

---

## 1. Tóm tắt dự án & Bối cảnh bàn giao

- **Mục tiêu sản phẩm:** Biến bộ thú cưng bám chuột 3D trên web (`cat-cursor.js` v2.0.0 — engine `CatRig / CatClips / CatController`) thành **ứng dụng desktop Windows siêu nhẹ**, chạy đè trong suốt (always-on-top, click-through) trên mọi ứng dụng.
- **Trạng thái hiện tại:** Đã hoàn thiện **MVP v1.0** bằng **Tauri v2 (Rust + WebView2)**, giữ nguyên 100% logic/đồ hoạ của `cat-cursor.js`, build ra bộ cài NSIS chạy được (~1.20 MiB trước khi nhúng 43 clip MP3 base64).
- **Lý do cần chuyển giai đoạn / tối ưu:** Bản Tauri v2 hiện tiêu tốn **~200 MB RAM** khi chạy thực tế. Chủ dự án mong muốn **tối ưu cực hạn (≤ 15–20 MB RAM)** bằng cách **chuyển toàn bộ sang ngôn ngữ native không qua JS/HTML/WebView**.

---

## 2. Yêu cầu sản phẩm (Requirements)

### 2.1. Yêu cầu chức năng (Functional Requirements — FR)

| ID    | Yêu cầu              | Chi tiết / Kỳ vọng                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                       | Trạng thái (v1.0)                                                    |
| ----- | -------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | -------------------------------------------------------------------- |
| FR-01 | Overlay trong suốt   | Cửa sổ không viền, nền trong suốt 100%, luôn nổi trên cùng (`TopMost`), xuyên chuột hoàn toàn (`Click-Through`), không hiện trên Taskbar, **không có menu nổi trên màn hình**.                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                           | ✅ Hoàn thành                                                         |
| FR-02 | Giữ con trỏ hệ thống | **Luôn giữ mũi tên chuột Windows gốc** để thao tác bấm/bôi đen chính xác.                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                | ✅ Hoàn thành                                                         |
| FR-03 | Đủ 7 thú / màu lông  | `black` (mèo đen), `orange` (mèo cam sọc), `dog` (chó nâu), `pug` (chó Pug), `dachshund` (chó lạp xưởng), `hamster` (hamster vàng), `rabbit` (thỏ xám).                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                  | ✅ Hoàn thành                                                         |
| FR-04 | Đủ 11 nhóm tương tác | (1) **Move**: đi bộ/chạy đuổi chuột; (2) **Left click**: vung chân trái; (3) **Right click**: vung chân phải; (4) **Middle click**: vung 2 chân; (5) **Drag yarn**: giữ chuột trái kéo > 10px → vươn vai nắm kéo; (6) **Load**: con trỏ Windows quay (`IDC_WAIT`/`IDC_APPSTARTING`) → ngồi hiện spinner; (7) **Scroll**: cuộn chuột → lăn 360°; (8) **Volume**: `VolumeUp` → kêu to (`MEOW!`), `VolumeDown`/`VolumeMute` → kêu nhỏ (`MEOW`) — **chỉ phím âm lượng mới meow, KHÔNG meow khi double-click chuột trái**; (9) **Shake gently**: lắc nhẹ → xoay 360° gừ gừ + tim; (10) **Shake hard**: lắc mạnh → xoay ngã chóng mặt + sao; (11) **Rest**: đứng yên → ngồi → nằm ngủ + `Zzz`. | ✅ Hoàn thành                                                         |
| FR-05 | Âm thanh theo loài   | 43 clip MP3 (`meow/mew`, `pat/pats`, `rub/drop`, `fall`, `roll` loop, `purr` loop, `sleep` loop, cùng bộ tiếng riêng cho dog/pug/dachshund/hamster/rabbit). Hỗ trợ bật/tắt & chỉnh âm lượng `0–100%`.                                                                                                                                                                                                                                                                                                                                                                                                                                                                                    | ✅ Hoàn thành (cần vá thêm 4 dòng `setVolume` trong JS nếu dùng v1.0) |
| FR-06 | Cửa sổ Cài đặt       | Chỉnh `coat`, `size` (0.25–4.0×), `sitAfter`, `sleepAfter`, bật/tắt **từng tương tác riêng lẻ**, bật/tắt âm thanh & âm lượng, nút thử nhanh động tác (`meow`, `stretch`, `roll`, `purr360`, `spinFall`, `pawLeft/Right/Both`, `loading`, `sleep`, `wake`), bật/tắt tự khởi động Windows.                                                                                                                                                                                                                                                                                                                                                                                                 | ✅ Hoàn thành                                                         |
| FR-07 | System Tray          | Biểu tượng ở góc phải dưới: chuột trái mở Cài đặt; chuột phải gồm *Mở cài đặt*, *Hiện / Ẩn thú*, *Thoát*. Đóng Cài đặt chỉ ẩn xuống Tray.                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                | ✅ Hoàn thành                                                         |
| FR-08 | Tự khởi động ẩn      | Hỗ trợ cờ `--hidden` khi khởi động cùng Windows (chỉ hiện thú, không bật bảng Cài đặt).                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                  | ✅ Hoàn thành                                                         |
| FR-09 | Lưu cấu hình         | Tự lưu JSON vào `%APPDATA%\com.catcursor.desktop\settings.json`, chịu lỗi khi thêm/bớt field.                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                            | ✅ Hoàn thành                                                         |
| FR-10 | Đa màn hình          | Tối thiểu không vỡ trên 1 màn hình; nâng cấp hỗ trợ đa màn hình **kể cả khác DPI scaling** (hiện tại khác DPI còn lệch/mờ).                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                              | 🟡 Một phần (cùng DPI OK)                                             |

### 2.2. Yêu cầu phi chức năng (Non-Functional Requirements — NFR)

| ID     | Chỉ tiêu                   | Hiện tại (Tauri v2)                       | Mục tiêu bản mới (Rust thuần)                 |
| ------ | -------------------------- | ----------------------------------------- | --------------------------------------------- |
| NFR-01 | RAM khi đang chạy (Active) | ~180–220 MB                               | **≤ 15–20 MB**                                |
| NFR-02 | RAM khi ngủ / đứng yên     | ~180–220 MB                               | **≤ 10–15 MB** (giải phóng buffer không dùng) |
| NFR-03 | CPU khi đứng yên / ngủ     | ~1–3% (canvas 60 FPS liên tục)            | **~0%** (giảm FPS hoặc tạm dừng khi idle)     |
| NFR-04 | Dung lượng file chạy/cài   | ~1.2–4 MB (+ WebView2 ngoài)              | **≤ 2–5 MB** (độc lập, không cần WebView2)    |
| NFR-05 | Thời gian khởi động        | ~1–2s (khởi tạo WebView2)                 | **< 200 ms**                                  |
| NFR-06 | Phụ thuộc hệ thống         | Cần WebView2 Runtime                      | **0 phụ thuộc ngoài** (chỉ Win32 chuẩn)       |
| NFR-07 | Độ mượt input              | `WH_MOUSE_LL` không mutex, gộp ~125Hz     | Giữ nguyên kiến trúc không chặn luồng OS      |
| NFR-08 | Quyền riêng tư             | `WH_KEYBOARD_LL` chỉ lọc `0xAD/0xAE/0xAF` | Giữ nguyên (không ghi log phím gõ)            |

---

## 3. Những gì ĐÃ LÀM (Hiện trạng codebase v1.0)

```text
cat-cursor-desktop/
├── ui/
│   ├── cat-cursor.js          # Engine gốc v2.0.0 + 43 MP3 base64 (var JV)
│   ├── overlay.html           # Cửa sổ trong suốt xuyên chuột, chỉ vẽ thú
│   └── settings.html          # Giao diện cài đặt dark-mode thuần HTML/CSS/JS
└── src-tauri/
    ├── Cargo.toml             # tauri 2, tauri-plugin-autostart 2, windows-sys 0.61, serde
    ├── build.rs               # tauri_build::build()
    ├── tauri.conf.json        # Cấu hình 2 cửa sổ overlay/settings + NSIS bundle
    ├── capabilities/
    │   └── default.json       # Quyền tối thiểu Tauri v2
    ├── icons/                 # icon.png, icon.ico (sinh từ `tauri icon logo.png`)
    └── src/
        ├── main.rs            # State, load/save JSON, commands, Tray, autostart, window events
        └── mouse_hook.rs      # WH_MOUSE_LL + WH_KEYBOARD_LL + GetCursorInfo polling + IPC thread
```

### Các quyết định kỹ thuật đã chốt
1. **Đã loại bỏ `dblclick → meow`** theo yêu cầu (chỉ phím Volume mới kêu meow, đúng hành vi `CatController.attach()` gốc).
2. **Không dùng `additionalBrowserArgs`** trên WebView2 để tránh lỗi trắng màn hình ở cấu hình đa cửa sổ (Tauri v2 / `wry` đã bật autoplay mặc định).
3. **Cài Tauri CLI bằng `npm`** (`@tauri-apps/cli@^2`) thay vì `cargo install tauri-cli` để tiết kiệm thời gian.
4. **Cấu hình `Cargo.toml` release profile** tối ưu kích thước: `opt-level = "s"`, `lto = true`, `codegen-units = 1`, `panic = "abort"`, `strip = true`.
5. **Tương thích `settings.json`**: Dùng `#[serde(rename_all = "camelCase", default)]` nên xoá field cũ (`doubleClickMeow`) vẫn không gây crash.

### Lỗi / Nợ kỹ thuật đã biết (Known Issues)
1. **Ăn ~200 MB RAM:** Nguyên nhân chi tiết ở mục 4.2.
2. **UIPI (User Interface Privilege Isolation) trên Windows:** Nếu người dùng thao tác trên cửa sổ chạy quyền **Administrator** (game/launcher/Task Manager...), app quyền thường không đè `TopMost` lên trên được và không nhận event hook từ cửa sổ đó. *Lưu ý:* Không nên ép `requireAdministrator` cứng vào manifest nếu muốn giữ `autostart` qua Registry.
3. **SmartScreen / Antivirus báo nhầm:** File `.exe` chưa ký số + có `WH_MOUSE_LL`/`WH_KEYBOARD_LL`.
4. **Khác DPI trên nhiều màn hình:** Một cửa sổ `overlay` trải toàn bộ virtual screen sẽ mờ/lệch trên màn có scale % khác màn chính.
5. **Không nhất quán tài liệu API âm thanh trong `cat-cursorCopy.js`:** Ghi chú mô tả `setSoundEnabled`/`playSound`/`data-volume`, nhưng code thực tế dùng `setSound`/`isSoundOn`/`sound`.
6. **Phục hồi Z-order cho `overlay`:** Khi bật lại thú (`toggle` / `set_settings`), nên gọi lại `overlay.show()` + `overlay.set_always_on_top(true)` để tránh Windows đẩy overlay xuống dưới.
7. **Kẹt quyền thư mục dữ liệu:** Nếu người dùng lần đầu cài/chạy app bằng Admin, `%APPDATA%\com.catcursor.desktop` hoặc `%LOCALAPPDATA%\com.catcursor.desktop` có thể kẹt quyền.

---

## 4. Kiến trúc hiện tại & Phân tích RAM

### 4.1. Sơ đồ luồng dữ liệu v1.0 (Tauri v2)
```text
[Windows OS]
   ├── WH_MOUSE_LL  ──► Atomic/thread_local ──► IPC thread (~125Hz) ──┐
   ├── WH_KEYBOARD_LL (chỉ 0xAD/0xAE/0xAF)  ──────────────────────────┼──► Tauri Event ──► [overlay.html WebView2]
   └── GetCursorInfo() (mỗi 150ms)          ──────────────────────────┘                         ├── cat-cursor.js (Canvas 2D + SDF)
                                                                                                └── Web Audio API (43 MP3 → PCM)
[settings.html WebView2] ◄──► Tauri Commands ◄──► AppState (Mutex<Settings>) ◄──► settings.json
[System Tray]            ◄──► main.rs
```

### 4.2. Vì sao tốn ~200 MB RAM?
1. **Hai tiến trình WebView2 song song:** `overlay` và `settings` đều tạo tiến trình renderer riêng; khi đóng `settings`, nó chỉ bị `hide()` nên **vẫn chiếm nguyên ~60–100 MB RAM**.
2. **Bề mặt compositor full màn hình trong suốt:** Cửa sổ `overlay` chiếm toàn bộ `1920×1080` (hoặc lớn hơn với màn 2K/4K/multi-monitor) dù con mèo chỉ vẽ trong khung ~200×200 px.
3. **Âm thanh giải mã sẵn 100% vào RAM:** Toàn bộ 43 MP3 trong `var JV` được `decodeAudioData` bung sang Float32 PCM ngay lúc mở app và giữ suốt vòng đời tiến trình.

---

## 5. Đánh giá phương án bỏ JS/HTML — Nên chọn công nghệ nào?

| Phương án                                                                                                               | RAM ước tính | Dung lượng    | Độ giống bản gốc             | Công sức | Đánh giá kiến trúc                                                                                                        |
| ----------------------------------------------------------------------------------------------------------------------- | ------------ | ------------- | ---------------------------- | -------- | ------------------------------------------------------------------------------------------------------------------------- |
| **A. Tối ưu Tauri v2 (Quick Win)** *(giữ JS, phá huỷ `settings` khi đóng, thu nhỏ `overlay` bám quanh mèo, lazy audio)* | ~60–110 MB   | ~2–5 MB       | **100%**                     | 1–2 ngày | Tốt nếu cần ra mắt nhanh, nhưng **không thể xuống < 50 MB** vì nền Chromium của WebView2.                                 |
| **B. Rust thuần + `windows-sys` + `UpdateLayeredWindow` + `tiny-skia` + `rodio` (lazy)**                                | **~6–18 MB** | **~1.5–4 MB** | Rất cao (nếu port chuẩn SDF) | 2–4 tuần | ⭐ **KHUYẾN NGHỊ** — Nhẹ tối đa, an toàn bộ nhớ, tái sử dụng trực tiếp `mouse_hook.rs`, không cần WebView hay GPU runtime. |
| **C. Rust thuần + `wgpu`**                                                                                              | ~35–75 MB    | ~8–15 MB      | Rất cao                      | 3–5 tuần | ❌ **Không nên** — chi phí driver DX12/Vulkan + shader làm mất lợi thế siêu nhẹ đối với sprite nhỏ.                        |
| **D. C/C++ Win32 + Direct2D/GDI+ + `miniaudio`**                                                                        | ~5–15 MB     | **~0.5–2 MB** | Rất cao                      | 2–4 tuần | Khả thi nếu đội ngũ mạnh C/C++ hơn Rust; đánh đổi độ an toàn bộ nhớ và tốc độ bảo trì.                                    |
| **E. C# (.NET NativeAOT) + Win32 + SkiaSharp**                                                                          | ~18–35 MB    | ~10–20 MB     | Rất cao                      | 2–3 tuần | Ổn nhưng nặng hơn Rust/C++ thuần và phải kéo thêm SkiaSharp native dll.                                                   |

### Kết luận kiến trúc
- **Nếu mục tiêu số 1 là siêu nhẹ (≤ 15–20 MB RAM, không WebView):** Chọn **Phương án B (Rust thuần CPU rendering)** — **KHÔNG dùng `wgpu`**.
- **Lưu ý thực tế:** Nếu đội ngũ chưa quen Rust 2D math / Win32, hãy làm **Phương án A (mất 1–2 ngày)** để hạ RAM ngay trước khi quyết định đầu tư 2–4 tuần cho Phương án B.

---

## 6. Kế hoạch di chuyển chi tiết sang Rust thuần (Phương án B — 0 JS/HTML)

### 6.1. Nguyên tắc thiết kế cốt lõi để đạt ≤ 15 MB RAM
1. **Cửa sổ sprite nhỏ thay vì full-screen:** Tạo 1 cửa sổ `WS_EX_LAYERED | WS_EX_TRANSPARENT | WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE` **kích thước động vừa khít quanh thú (~240×240 px)**, chỉ nới rộng tạm khi hiện bong bóng `MEOW!`/`WOOF!` hoặc `Zzz`/tim. Cập nhật pixel bằng **`UpdateLayeredWindow`**.
2. **Dựng hình CPU bằng `tiny-skia` (hoặc rasterizer ARGB trực tiếp):** Tái hiện chính xác thuật toán gốc (phép chiếu nghiêng 22°, lưới SDF, làm mờ 2 lượt, marching squares, fill sticker + lông + sọc + mắt/miệng/spinner + rim light + bóng đổ nhiều lớp).
3. **Âm thanh lazy-load từ file MP3 gốc (bỏ base64):** Tách 43 file MP3 ra thư mục `assets/audio/` (hoặc `include_bytes!` nén sẵn trong binary), chỉ decode khi chuẩn bị phát clip của **đúng loài đang chọn** (`rodio` + `symphonia`), giải phóng ngay clip loài khác khi đổi thú.
4. **Adaptive Frame Rate (tiết kiệm CPU):**
   - Di chuyển / chạy / click / lăn / lắc: **60 FPS**
   - Ngồi / đứng yên / idle: **24–30 FPS**
   - Đang ngủ (`sleep`): **10–15 FPS** (chỉ đủ nhịp thở + `Zzz`)
   - Khi ẩn thú (`enabled = false`): **0 FPS** (dừng timer render hoàn toàn!)
5. **UI Cài đặt tối giản:**
   - **Khởi đầu:** Menu System Tray Win32 đầy đủ (nhẹ gần như 0 MB).
   - **Cửa sổ Cài đặt (khi cần):** Win32 native dialog (`CreateWindowExW` + controls chuẩn) — **chỉ tạo khi mở, `DestroyWindow` khi đóng** → 0 MB RAM lúc bình thường!

### 6.2. Cấu trúc thư mục mục tiêu (`rust-native/`)

```text
rust-native/
├── Cargo.toml
├── build.rs                       # Nhúng manifest DPI Per-Monitor v2 + icon .ico
├── assets/
│   └── audio/                     # 43 file .mp3 tách từ var JV (bỏ base64!)
└── src/
    ├── main.rs                    # Entrypoint, single-instance mutex, Win32 message loop
    ├── config.rs                  # Settings struct + đọc/ghi settings.json + autostart Registry
    ├── input_hook.rs              # Tái sử dụng mouse_hook.rs (WH_MOUSE_LL, WH_KEYBOARD_LL, GetCursorInfo)
    ├── audio.rs                   # AudioEngine (rodio/symphonia), lazy decode theo loài, loops + volume
    ├── overlay_win.rs             # Cửa sổ WS_EX_LAYERED nhỏ + UpdateLayeredWindow + DPI per-monitor
    ├── tray_ui.rs                 # Win32 Shell_NotifyIconW + PopupMenu
    ├── settings_ui.rs             # Win32 native dialog (tạo khi mở, huỷ hẳn khi đóng)
    └── engine/
        ├── mod.rs
        ├── pose.rs                # Port từ CatPose (rest, make, merge, lerp, wrap)
        ├── math3d.rs              # Vector/Quaternion/Projection 22°/IK 2 khớp (YV)
        ├── sdf.rs                 # Ellipsoid 2D projection, SDF grid, box blur, marching squares
        ├── rig.rs                 # Port từ CatRig (body/legs/tail/head/ears/stripes/eyes/mouth/spinner/rim/shadow)
        ├── fx.rs                  # Bong bóng chữ vector (MEOW!/WOOF!/ARF!/SQUEAK!/THUMP!), Zzz, hearts, stars, purr, impact
        ├── clips_cat.rs           # Port 16 clip gốc của mèo (CatClips)
        ├── clips_animals.rs       # Override clip cho dog, pug, dachshund, hamster, rabbit
        ├── species/
        │   ├── dog.rs             # Paint/ears/skull cho dog, pug, dachshund
        │   ├── hamster.rs         # Paint/ears/skull cho hamster
        │   └── rabbit.rs          # Paint/ears/skull cho rabbit
        └── controller.rs          # Port từ CatController (shake detector, gait matcher, Hermite blend, spring, footsteps)
```

### 6.3. Danh sách crate khuyến nghị (tối giản)

```toml
[dependencies]
windows-sys = { version = "0.61", features = [
    "Win32_Foundation",
    "Win32_Graphics_Gdi",
    "Win32_System_LibraryLoader",
    "Win32_System_Registry",
    "Win32_System_Threading",
    "Win32_UI_HiDpi",
    "Win32_UI_Input_KeyboardAndMouse",
    "Win32_UI_Shell",
    "Win32_UI_WindowsAndMessaging",
] }
tiny-skia = "0.11"          # Vẽ 2D anti-aliased siêu nhẹ trên CPU Pixmap (premultiplied RGBA)
rodio = "0.20"              # (Hoặc kira/cpal+symphonia) phát MP3, hỗ trợ loop + volume
serde = { version = "1", features = ["derive"] }
serde_json = "1"
```

### 6.4. Lộ trình thực hiện theo 5 chặng (Milestones)

#### **Chặng 0 — Quick Win trên bản Tauri & Chuẩn bị mốc đối chiếu**
- [ ] Tách 43 chuỗi base64 trong `var JV` thành các file `.mp3` thật tại `assets/audio/` và kiểm tra bản quyền tài nguyên.
- [ ] Viết script Node nhỏ dùng `cat-cursor.js` gốc xuất **bộ ảnh tham chiếu (Golden Snapshots)** cho 7 loài × 11 tư thế chính để so sánh pixel khi port sang Rust.
- [ ] *(Tuỳ chọn)* Sửa nhanh bản Tauri hiện tại: huỷ `settings` window khi đóng (`window.destroy()` thay vì `hide()`), thêm `overlay.show()` + `set_always_on_top(true)` khi bật thú.
- **Tiêu chí đạt:** Có bộ 43 MP3 sạch + bộ ảnh mẫu đối chiếu + quyết định giữ/bỏ Tauri.

#### **Chặng 1 — Bộ khung Win32 + `tiny-skia` + Input Hook**
- [ ] Khởi tạo `rust-native/` với `overlay_win.rs` (`WS_EX_LAYERED`, `UpdateLayeredWindow`, Per-Monitor DPI v2).
- [ ] Port `input_hook.rs` từ `src-tauri/src/mouse_hook.rs` (bỏ phụ thuộc `tauri`).
- [ ] Thêm Single-Instance Named Mutex (tránh mở 2 con mèo trùng nhau).
- [ ] Vẽ thử hình tròn di chuyển theo chuột trên cửa sổ nhỏ 240×240 px.
- **Tiêu chí đạt:** RAM ≤ 5 MB, click xuyên qua 100%, không khựng chuột 1000Hz, đúng toạ độ trên cả 2 màn khác DPI.

#### **Chặng 2 — Engine lõi & Mèo (`black` / `orange`)**
- [ ] Port `pose.rs`, `math3d.rs`, `sdf.rs`, `rig.rs` (bản mèo trước: outline sticker, fur, sọc cam, mắt, miệng, spinner, bóng đổ, rim light).
- [ ] Port `clips_cat.rs` (16 clip) và `controller.rs` (bám chuột, click trái/phải/giữa, drag stretch, loading, scroll roll, shake soft/hard, idle→sit→sleep).
- [ ] Áp dụng adaptive FPS (60 / 30 / 12 / 0).
- [ ] Viết unit test so khớp output toạ độ khớp xương (`CatRig.solve`) giữa JS gốc và Rust trên 10 pose mẫu.
- **Tiêu chí đạt:** Mèo đen & cam chạy mượt đủ 11 tương tác, nhìn sát bản gốc, RAM ≤ 10–12 MB, CPU khi ngủ ≈ 0%.

#### **Chặng 3 — FX, Âm thanh & Giao diện Tray/Settings native (3–4 ngày)**
- [ ] Port `fx.rs` (bong bóng comic `MEOW!` + nét rung chữ viết tay, `Zzz`, tim, sao chóng mặt, sóng `purr`, vạch va chạm).
- [ ] Cài đặt khung `overlay_win` tự nới kích thước khi hiện bong bóng `MEOW!`/`Zzz` và thu gọn lại khi hết.
- [ ] Port `audio.rs` (lazy decode đúng loài đang dùng, hỗ trợ loop `roll`/`purr`/`sleep`, volume 0–100%, mute).
- [ ] Hoàn thiện `config.rs` (đọc/ghi JSON cùng đường dẫn v1.0 để nâng cấp không mất cài đặt + autostart Registry `--hidden`), `tray_ui.rs`, `settings_ui.rs` (huỷ hẳn cửa sổ khi đóng).
- **Tiêu chí đạt:** Đủ tính năng ngang v1.0 cho mèo đen/cam, RAM ≤ 15 MB.

#### **Chặng 4 — Mở rộng 5 loài còn lại (4–6 ngày)**
- [ ] Port `species/dog.rs` (`dog`, `pug`, `dachshund`), `species/hamster.rs`, `species/rabbit.rs`.
- [ ] Port `clips_animals.rs` và bảng chữ `WOOF!`, `ARF!`, `SQUEAK!`, `THUMP!`.
- [ ] Kiểm chứng bằng bộ Golden Snapshots ở Chặng 0 + âm thanh riêng từng loài.
- **Tiêu chí đạt:** Đủ 7/7 loài, đủ 11/11 tương tác, không rò rỉ RAM khi đổi loài liên tục 50 lần.

#### **Chặng 5 — Đóng gói, Kiểm thử đa máy & Phát hành (2–3 ngày)**
- [ ] Đóng gói bằng NSIS (hoặc phân phối 1 file portable `.exe` duy nhất).
- [ ] Kiểm thử trên: Windows 10 sạch, Windows 11, màn 100%/125%/150% DPI, đa màn hình, chuột polling 1000Hz, phần mềm diệt virus phổ biến (Windows Defender).
- [ ] Cân nhắc **ký số (Code Signing)** nếu phát hành công khai để hết cảnh báo SmartScreen.
- [ ] Kiểm tra & ghi rõ **license/credit** tác giả gốc của `cat-cursor.js` và bộ âm thanh nếu phân phối rộng rãi.

### 6.5. Rủi ro kỹ thuật & Cách giảm thiểu
- **Khó giống 100% SDF/marching squares:** Giữ `cat-cursor.js` làm test oracle — dump giá trị số của `fA()` (khớp xương) và lưới SDF ở vài frame cụ thể từ Node.js để đối chiếu sai số `< 0.01`.
- **Sai màu premultiplied alpha với `UpdateLayeredWindow`:** `tiny-skia` xuất RGBA premultiplied, nhưng Win32 `BITMAPINFO` cần **BGRA premultiplied** → nhớ đảo kênh `R ↔ B` và lật đúng hướng top-down (`biHeight = -(h as i32)`).
- **Vẫn gặp giới hạn UIPI với game/app chạy Admin:** Ghi rõ trong tài liệu người dùng; không ép `requireAdministrator` mặc định vì hỏng autostart Registry. Nếu người dùng thật sự cần, hướng dẫn tự bật *Compatibility → Run as administrator* hoặc dùng *Task Scheduler (Run with highest privileges)*.
- **Thời gian build tăng khi thêm `symphonia`/`rodio`:** Bật feature tối giản chỉ decode **MP3** (tắt FLAC/OGG/WAV/AAC thừa).

---

## 7. Tài liệu kiểm thử nhanh (QA Checklist)

- [ ] Nền quanh thú trong suốt 100%, không viền đen/răng cưa ở scale 100%, 125%, 150%.
- [ ] Click/bôi đen/cuộn trên desktop, trình duyệt, app khác đi xuyên qua bình thường.
- [ ] Chuột trái / phải / giữa vung đúng chân; giữ kéo > 10px chuyển mượt sang vươn vai (`rub` → `drop`).
- [ ] Double-click chuột trái **KHÔNG** kêu meow; chỉ phím `VolumeUp` kêu to (`MEOW!`), `VolumeDown`/`VolumeMute` kêu nhỏ (`MEOW`).
- [ ] Khi con trỏ Windows quay (`IDC_WAIT`/`IDC_APPSTARTING`), thú ngồi và hiện vòng quay loading.
- [ ] Cuộn chuột → lăn 360°; lắc nhẹ → xoay 360° + tim + purr; lắc mạnh → xoay ngã chóng mặt + sao.
- [ ] Đứng yên → ngồi → ngủ (`Zzz` + âm thanh ngủ lặp tối đa ~14s rồi im); di chuột tỉnh dậy.
- [ ] Đổi cả 7 loài liên tục không giật, không giữ tiếng loop loài cũ, không tăng RAM tích luỹ.
- [ ] Bật tự khởi động Windows → đăng xuất/đăng nhập lại → thú tự lên, không hiện bảng Cài đặt.
- [ ] Theo dõi Task Manager 10 phút: RAM ổn định, CPU khi ngủ ≈ 0%.

---

## 8. Hướng dẫn sử dụng & Build bản v1.0 hiện tại (User & Dev Guide)

### 8.1. Dành cho người dùng cuối
- **Cài đặt:** Chạy `CatCursor_1.0.0_x64-setup.exe` (Windows 10/11 64-bit). Nếu hiện bảng xanh SmartScreen *"Windows protected your PC"* → bấm **More info → Run anyway**.
- **Điều khiển:** App chạy ngầm ở **khay hệ thống (System Tray)** góc phải dưới màn hình.
  - Chuột trái vào icon: mở **Cài đặt** (đổi thú, kích thước, thời gian ngồi/ngủ, âm thanh, bật/tắt từng tương tác, thử động tác).
  - Chuột phải vào icon: **Mở cài đặt / Hiện – Ẩn thú / Thoát**.
  - Bấm nút **X** ở cửa sổ Cài đặt chỉ ẩn xuống khay hệ thống (thú vẫn chạy).
- **Khắc phục nhanh:**
  - *Mở app không thấy thú:* Bấm `Win + D` về Desktop kiểm tra. Nếu chỉ mất khi mở game/app chạy Admin → đó là cơ chế UIPI của Windows (chuột phải shortcut `CatCursor` → **Properties → Compatibility → Run this program as an administrator**).
  - *Bị Antivirus chặn:* Kiểm tra **Windows Security → Protection history** và chọn **Allow / Restore**.
  - *Cài lỗi WebView2 trên Win 10 cũ:* Tải cài **Microsoft Edge WebView2 Runtime** từ trang Microsoft.

### 8.2. Dành cho lập trình viên (Build bản v1.0 hiện tại)
- **Yêu cầu:** Rust (`rustup`), Visual Studio Build Tools (*Desktop development with C++*), Node.js (đã kèm `npm`), Tauri CLI v2:
  ```powershell
  Set-ExecutionPolicy -Scope CurrentUser RemoteSigned
  npm install -g @tauri-apps/cli@^2
  ```
- **Chạy dev / đóng gói release:**
  ```powershell
  tauri icon logo.png     # Sinh src-tauri/icons/icon.png & icon.ico (chỉ làm khi đổi icon)
  tauri dev               # Chạy thử
  tauri build             # Xuất .exe & bộ cài NSIS tại src-tauri/target/release/bundle/nsis/
  ```
- **File cấu hình người dùng:** `%APPDATA%\com.catcursor.desktop\settings.json`.
- **Reset khi kẹt quyền/cấu hình:** Thoát app rồi xoá `%APPDATA%\com.catcursor.desktop` và `%LOCALAPPDATA%\com.catcursor.desktop`.
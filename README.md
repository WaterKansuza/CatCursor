Đọc kỹ HANDOFF.md để nắm toàn bộ bối cảnh, sau đó thực hiện đúng từng chặng trong RUST_MIGRATION_PROMPT.md.
Bắt buộc giữ nguyên ui/ và src-tauri/ làm đối chiếu chuẩn (Golden Reference), không dùng JS/HTML/WebView2 hay wgpu trong rust-native/.
Sau mỗi chặng phải chạy đầy đủ cổng kiểm tra (check, test, clippy, build --release, đối chiếu chuẩn), sửa sạch lỗi thật sự, in báo cáo ngắn rồi mới chuyển sang chặng kế tiếp.
Bắt đầu từ Chặng 0.
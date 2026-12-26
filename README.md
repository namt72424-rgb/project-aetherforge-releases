# PROJECT AETHERFORGE v4.0.0 — "OMEGA REALITY"

**Official Binary-Only Distribution / Kho Phân Phối Bản Cài Đặt Chính Thức**

[![Version](https://img.shields.io/badge/release-v4.0.0--OMEGA%20REALITY-f59e0b)](https://github.com/namt72424-rgb/project-aetherforge-releases/releases/latest)
[![Platform](https://img.shields.io/badge/platform-Windows%20%7C%20Linux%20x64-0ea5e9)](https://github.com/namt72424-rgb/project-aetherforge-releases/releases/latest)
[![Web Demo](https://img.shields.io/badge/web%20demo-Cloudflare%20Pages-22c55e)](https://aetherforge-web-demo.pages.dev)
[![License](https://img.shields.io/badge/license-Proprietary%20All%20Rights%20Reserved-ef4444)](./LICENSE)

> **Notice:** This repository distributes **official compiled binaries and installers only**. Project Aetherforge source code is **private and proprietary** (closed-source). See [LICENSE](./LICENSE).
>
> **Lưu ý:** Kho lưu trữ này **chỉ phân phối các gói cài đặt và tệp thực thi chính thức**. Mã nguồn của Project Aetherforge là **riêng tư và độc quyền** (đóng nguồn). Xem [LICENSE](./LICENSE).

---

## Quick Links / Liên Kết Nhanh

- **Latest Desktop Releases / Bản Cài Đặt PC Mới Nhất:** https://github.com/namt72424-rgb/project-aetherforge-releases/releases/latest
- **Live Web Demo (Desktop & Android Touch) / Bản Chơi Thử Trên Web:** https://aetherforge-web-demo.pages.dev

---

## Edition Comparison / So Sánh Phiên Bản

| Feature / Tính năng | Web Demo (`web_demo`) | Full PC Edition (`desktop_full`) |
| --- | --- | --- |
| World Size / Kích thước thế giới | 600 m x 600 m sector (`300 m` half-extent) | Unlimited 64-bit FloatingOrigin / Không giới hạn |
| Max Parts per Assembly / Số chi tiết tối đa | 250 parts | 10,000 parts |
| Starter Blueprints / Mẫu lắp ráp có sẵn | 4 (`rover_4x4`, `vtol_craft`, `mini_refinery`, `maglev_hyper_sled`) | All starter blueprints / Mở khóa toàn bộ |
| STEM Challenges / Thử thách STEM | First 2 challenges / 2 thử thách đầu | All 8 challenges / Toàn bộ 8 thử thách |
| LAN / WebRTC Co-op | Not included / Không bao gồm | Enabled / Hỗ trợ đầy đủ |
| Save Storage / Lưu trữ thế giới | Browser storage (IndexedDB) | Native disk saves (Tauri v2 IPC) |
| Platform / Nền tảng | Modern WebGL2 browsers & Android touch | Windows 10/11 x64 & Linux x64 |

---

## English — Download, Install & Verify

### What's New in v4.0.0 "OMEGA REALITY"
- **Rapier3D Spawn/Drop Stability Fix:** Per-step `resetForces`/`resetTorques`, per-assembly `CollisionGroups`/`SolverGroups`, 5-point terrain AABB placement, and 0.28s settle damping.
- **New Numerical Solvers (`MathSolvers.ts`):** Bounded RK4 ODE, singularity-safe DLS 2-DOF/3-DOF IK, MNA circuit solver, Euler-Bernoulli, Von-Mises, thermal shock, Arrhenius, Antoine, ISA, and Sutton-Graves.
- **11 New Parts & 2 New Starter Blueprints:** `maglev_rail`, `eddy_brake`, `rocket_decoupler`, `aero_parachute`, `orbital_satellite`, `acoustic_sonar`, `winch_cable`, `electromagnet_grapple`, `lightning_rod`, `floodlight_lamp`, and `shaped_charge` (plus `maglev_hyper_sled` unlocked in `web_demo`).
- **Expanded Chemistry & World Events:** 58 SI materials, 48 stoichiometric reactions (Haber-Bosch, Kroll Ti, Contact H2SO4, Ostwald, Claus, Catalytic Cracking), and `WorldEventDirector` (`thunderstorm`, `eclipse`, `eruption`, `aurora`).
- **Schema v6 & 8 STEM Challenges:** Seamless v5 -> v6 save migration and 8 live engineering challenges.

### Download & Install — Windows (x64)
1. Open [Latest Releases](https://github.com/namt72424-rgb/project-aetherforge-releases/releases/latest) and download one of:
   - **`*.exe` (NSIS Setup)** — Recommended for standard per-user or desktop installation.
   - **`*.msi` (Windows Installer)** — Recommended for enterprise or MSI-managed deployments.
2. Also download **`SHA256SUMS.txt`** from the same release to verify integrity before running.
3. Launch the installer and follow the setup prompts (WebView2 Runtime is installed automatically if missing).

### Download & Install — Linux (x64)
1. Open [Latest Releases](https://github.com/namt72424-rgb/project-aetherforge-releases/releases/latest) and download one of:
   - **`*.AppImage`** — Portable single-file executable (no root required).
   - **`*.deb`** — Native Debian / Ubuntu package (requires `libwebkit2gtk-4.1-0` and `libgtk-3-0`).
2. Also download **`SHA256SUMS.txt`** from the same release.
3. Run using your preferred format:

   **AppImage:**
   ```bash
   chmod +x ./Project\ Aetherforge_*_amd64.AppImage
   ./Project\ Aetherforge_*_amd64.AppImage
   ```

   **Debian / Ubuntu (`.deb`):**
   ```bash
   sudo apt install ./Project\ Aetherforge_*_amd64.deb
   ```

### Android & Mobile Devices
Native installers currently target **Windows x64** and **Linux x64** only. **Android** (and other mobile devices) are supported via the **Web Demo mobile touch mode** in a modern WebGL2 browser at:
https://aetherforge-web-demo.pages.dev

### Verify File Integrity (`SHA256SUMS.txt`)
Always verify your downloaded installer matches the official SHA-256 checksum published with the release.

**Windows (PowerShell):**
```powershell
# Replace the filename with the exact installer you downloaded
$file = "Project Aetherforge_4.0.0_x64-setup.exe"
$actual = (Get-FileHash -Path $file -Algorithm SHA256).Hash.ToLower()
Write-Host "Actual SHA256: $actual"
Select-String -Path .\SHA256SUMS.txt -SimpleMatch $file
```
Confirm the printed hash matches the corresponding line in `SHA256SUMS.txt`.

**Linux (Bash):**
```bash
sha256sum -c --ignore-missing SHA256SUMS.txt
```
Expected output: `<installer-filename>: OK`.

### System Requirements
- **Windows:** Windows 10/11 (64-bit), GPU with WebGL2 support, Microsoft Edge WebView2 Runtime (auto-bootstrapped by installer), 4 GB+ RAM (8 GB+ recommended).
- **Linux:** Ubuntu 22.04+ / Debian 12+ (64-bit) or equivalent, `libwebkit2gtk-4.1-0` and `libgtk-3-0`, GPU with WebGL2 support, 4 GB+ RAM (8 GB+ recommended).
- **Web Demo:** Modern Chromium, Firefox, or Safari with WebGL2 enabled.

---

## Tiếng Việt — Tải Xuống, Cài Đặt & Xác Minh

### Điểm Mới Trong v4.0.0 "OMEGA REALITY"
- **Sửa triệt để lỗi vật lý spawn/thả kích trên Rapier3D:** `resetForces`/`resetTorques` mỗi bước, `CollisionGroups`/`SolverGroups` chống tự va chạm theo cụm lắp ráp, căn chỉnh AABB địa hình 5 điểm và giảm chấn ổn định 0.28s.
- **Bộ giải số học mới (`MathSolvers.ts`):** RK4 ODE giới hạn, DLS IK 2-DOF/3-DOF chống kỳ dị, mạch MNA Kirchhoff, Euler-Bernoulli, Von-Mises, sốc nhiệt, Arrhenius, Antoine, ISA và Sutton-Graves.
- **11 chi tiết mới & 2 mẫu lắp ráp mới:** `maglev_rail`, `eddy_brake`, `rocket_decoupler`, `aero_parachute`, `orbital_satellite`, `acoustic_sonar`, `winch_cable`, `electromagnet_grapple`, `lightning_rod`, `floodlight_lamp`, `shaped_charge` (đã mở khóa `maglev_hyper_sled` trên bản `web_demo`).
- **Mở rộng hóa học & sự kiện thế giới:** 58 vật liệu SI, 48 phản ứng hóa học (Haber-Bosch, Kroll Ti, Contact H2SO4, Ostwald, Claus, Catalytic Cracking) cùng `WorldEventDirector` (`thunderstorm`, `eclipse`, `eruption`, `aurora`).
- **Schema lưu trữ v6 & 8 thử thách STEM:** Nâng cấp dữ liệu v5 -> v6 an toàn và 8 thử thách kỹ thuật đo trực tiếp từ mô phỏng.

### Tải Xuống & Cài Đặt — Windows (x64)
1. Truy cập [Bản Phát Hành Mới Nhất](https://github.com/namt72424-rgb/project-aetherforge-releases/releases/latest) và tải một trong hai tệp:
   - **`*.exe` (NSIS Setup)** — Khuyên dùng cho cài đặt thông thường trên Windows.
   - **`*.msi` (Windows Installer)** — Phù hợp triển khai quản trị bằng MSI.
2. Tải thêm tệp **`SHA256SUMS.txt`** trong cùng bản phát hành để kiểm tra tính toàn vẹn.
3. Chạy bộ cài và làm theo hướng dẫn (WebView2 Runtime sẽ tự động tải nếu máy chưa có).

### Tải Xuống & Cài Đặt — Linux (x64)
1. Truy cập [Bản Phát Hành Mới Nhất](https://github.com/namt72424-rgb/project-aetherforge-releases/releases/latest) và tải một trong hai tệp:
   - **`*.AppImage`** — Bản chạy trực tiếp (không cần cài đặt hay quyền root).
   - **`*.deb`** — Gói cài đặt cho Ubuntu / Debian (yêu cầu `libwebkit2gtk-4.1-0` và `libgtk-3-0`).
2. Tải thêm tệp **`SHA256SUMS.txt`** cùng bản phát hành.
3. Khởi chạy hoặc cài đặt:

   **AppImage:**
   ```bash
   chmod +x ./Project\ Aetherforge_*_amd64.AppImage
   ./Project\ Aetherforge_*_amd64.AppImage
   ```

   **Debian / Ubuntu (`.deb`):**
   ```bash
   sudo apt install ./Project\ Aetherforge_*_amd64.deb
   ```

### Lưu Ý Cho Android & Thiết Bị Di Động
Hiện tại bộ cài đặt gốc (native) chỉ hỗ trợ **Windows x64** và **Linux x64**. Thiết bị **Android** (và di động khác) được hỗ trợ thông qua **chế độ cảm ứng trên bản Web Demo** tại:
https://aetherforge-web-demo.pages.dev

### Kiểm Tra Tính Toàn Vẹn Tệp (`SHA256SUMS.txt`)
Luôn đối chiếu mã băm SHA-256 của tệp cài đặt với `SHA256SUMS.txt` chính thức trước khi chạy.

**Windows (PowerShell):**
```powershell
# Thay ten tep dung voi bo cai ban da tai
$file = "Project Aetherforge_4.0.0_x64-setup.exe"
$actual = (Get-FileHash -Path $file -Algorithm SHA256).Hash.ToLower()
Write-Host "Actual SHA256: $actual"
Select-String -Path .\SHA256SUMS.txt -SimpleMatch $file
```
Đảm bảo chuỗi mã băm trùng khớp với dòng tương ứng trong `SHA256SUMS.txt`.

**Linux (Bash):**
```bash
sha256sum -c --ignore-missing SHA256SUMS.txt
```
Kết quả hợp lệ sẽ hiển thị: `<ten-tep>: OK`.

### Yêu Cầu Hệ Thống
- **Windows:** Windows 10/11 (64-bit), GPU hỗ trợ WebGL2, Microsoft Edge WebView2 Runtime (tự động cài nếu thiếu), RAM 4 GB+ (khuyên dùng 8 GB+).
- **Linux:** Ubuntu 22.04+ / Debian 12+ (64-bit) hoặc tương đương, `libwebkit2gtk-4.1-0` và `libgtk-3-0`, GPU hỗ trợ WebGL2, RAM 4 GB+ (khuyên dùng 8 GB+).
- **Web Demo:** Trình duyệt Chromium, Firefox hoặc Safari phiên bản mới có bật WebGL2.

---

## Copyright & Proprietary Notice / Bản Quyền

`Copyright (c) 2026 Project Aetherforge. All Rights Reserved.`

Project Aetherforge is **proprietary closed-source software**. Redistribution, modification, reverse engineering, or decompilation of the Software or its compiled binaries is prohibited without prior express written permission. See [LICENSE](./LICENSE) for complete terms.

Project Aetherforge là **phần mềm đóng nguồn độc quyền**. Mọi hành vi sao chép, phân phối lại, chỉnh sửa hoặc dịch ngược phần mềm và tệp nhị phân khi chưa có sự cho phép bằng văn bản đều bị nghiêm cấm. Xem [LICENSE](./LICENSE) để biết đầy đủ điều khoản.

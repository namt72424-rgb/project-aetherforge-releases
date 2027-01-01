# PROJECT AETHERFORGE A18.36.2 — "HYPERFORGE APEX"

**Official Binary-Only Distribution / Kho Phân Phối Bản Cài Đặt Chính Thức**

[![Version](https://img.shields.io/badge/release-A18.36.2--HYPERFORGE%20APEX-f59e0b)](https://github.com/namt72424-rgb/project-aetherforge-releases/releases/latest)
[![Platform](https://img.shields.io/badge/platform-Windows%20%7C%20Linux%20x64-0ea5e9)](https://github.com/namt72424-rgb/project-aetherforge-releases/releases/latest)
[![Web Demo](https://img.shields.io/badge/web%20demo-Cloudflare%20Pages-22c55e)](https://aetherforge-web-demo.pages.dev)
[![License](https://img.shields.io/badge/license-Proprietary%20All%20Rights%20Reserved-ef4444)](./LICENSE)

> **Notice:** This repository distributes **official compiled binaries and installers only**. Project Aetherforge source code is **private and proprietary** (closed-source). See [LICENSE](./LICENSE).
>
> **Lưu ý:** Kho lưu trữ này **chỉ phân phối các gói cài đặt và tệp thực thi chính thức**. Mã nguồn của Project Aetherforge là **riêng tư và độc quyền** (đóng nguồn). Xem [LICENSE](./LICENSE).

---

## Quick Links / Liên Kết Nhanh

- **Latest Desktop Releases / Bản Cài Đặt PC Mới Nhất (`v18.36.2`):** https://github.com/namt72424-rgb/project-aetherforge-releases/releases/tag/v18.36.2
- **Live Web Demo (Desktop & Android Touch) / Bản Chơi Thử Trên Web:** https://aetherforge-web-demo.pages.dev

---

## Edition Comparison / So Sánh Phiên Bản

| Feature / Tính năng | Web Demo (`web_demo`) | Full PC Edition (`desktop_full`) |
| --- | --- | --- |
| World Size / Kích thước thế giới | 600 m x 600 m sector (`300 m` half-extent) | Unlimited 64-bit FloatingOrigin / Không giới hạn |
| Max Parts per Assembly / Số chi tiết tối đa | 250 parts | 10,000 parts |
| Starter Blueprints / Mẫu lắp ráp có sẵn | 4 (`rover_4x4`, `vtol_craft`, `mini_refinery`, `maglev_hyper_sled`) | All 11 starter blueprints / Mở khóa toàn bộ |
| 3D Blender 4.0.2 GLB Assets / Mô hình 3D Blender | All 45 `.glb` models (`3.74 MB`) | All 45 `.glb` models (`3.74 MB`) |
| STEM Challenges / Thử thách STEM | First 2 challenges / 2 thử thách đầu | All 8 challenges / Toàn bộ 8 thử thách |
| LAN / WebRTC Co-op | Not included / Không bao gồm | Enabled / Hỗ trợ đầy đủ |
| Save Storage / Lưu trữ thế giới | Browser storage (IndexedDB, schema v8) | Native disk saves (Tauri v2 IPC, schema v8) |
| Platform / Nền tảng | Modern WebGL2 browsers & Android touch | Windows 10/11 x64 & Linux x64 |

---

## English — Download, Install & Verify

### What's New in A18.36.2 "HYPERFORGE APEX" (SemVer `18.36.2`)
- **Security Hardening A18.36.2:** Enabled Layer-3 JavaScript obfuscation on **both** `dist-desktop` and `dist-web-demo` production builds (`aetherforgeAppObfuscatorPlugin`), hardened CSP (`script-src 'self' 'wasm-unsafe-eval'`, `object-src 'none'`, `base-uri 'self'`, `form-action 'self'`) + HSTS/COOP/CORP/`X-Permitted-Cross-Domain-Policies` headers, hardened LAN relay (`maxPayload: 2 MiB`, `MAX_PEERS = 32`, `MAX_ROOMS = 16`, strict origin allowlist, no wildcard CORS), patched `minimatch` (`^11.0.33`, `0` npm audit vulnerabilities), scoped GitHub Actions to `contents: read` with `RELEASE_TAG` validation, added pre-commit secret scanning in `deploy-all.sh`, and added CI assertions for `0` `__AETHERFORGE_DEBUG__` and `0` `sourceMappingURL` occurrences in `dist-desktop/`. `schemaVersion = 8` unchanged.
- **Included from A18.36.1 (HUD Overlap & Post-Spawn GPU/SwiftShader Perf):** Fixed HUD overlap across `11/11` desktop (`1280×720`, `253.8px` Chat↔Auto-Rig clearance) & `12/12` mobile (`844×390`) states, and fixed the post-spawn GPU/SwiftShader stall (`2,028 ms → 131.1 ms/frame`, `15.5×` faster, zero spawn FPS drop, screenshots `3.24 s` desktop / `1.92 s` mobile, `0` console errors).
- **45 Blender 4.0.2 `.glb` Models & Sculpted 3D VFX (`3.738 MiB`):** 35 engineering/Scrap-Mechanic parts, 7 sculpted 3D VFX (`vfx_shock_diamond`, `vfx_shockwave_torus`, `vfx_weld_starburst`, `vfx_vapor_cone`, `vfx_parachute_canopy`, `vfx_sonar_dome`, `vfx_geyser_vent`), plus `char_engineer`, `tool_mechanic_gun`, and `env_crystal_cluster` (all `< 240 KiB`, SHA-256 verified, `sharedBlenderGeo` safe).
- **Scrap-Mechanic Live Coach `[F6]` / `[?]` & Practice Chassis:** Compact 6-step bilingual guide (`7.43%` area) with 1-click **Spawn Practice Chassis** (unwired 4x4 on lift) ready for hands-on wiring or `Auto-Rig`.
- **Multi-Tool, Kinetic Wrench, Wire Toggle, Full Undo/Redo & Sequencer:** 1st-person PBR `tool_mechanic_gun` viewmodel (6 materials + mode-reactive glow & recoil), `[1]` Kinetic Wrench impulse (`120–4200 N·s`), A→B wire toggle disconnect (`remove_wire`), full delete+wire `Ctrl+Z`/`Ctrl+Y` undo/redo, Bearing/Piston Sequencer (`-180°..+180°`, `1..120 RPM`, Oscillate Loop) inside PLC modal, and Catalog `[B]` `+5..+9` quick-assign chips.
- **Multiphysics & Clean Energy (`schemaVersion = 8`):** Wing-in-Ground-Effect (`1.0–1.35×` lift + reduced induced drag), Regenerative Braking (`η = 0.72` charging `battery_bank` + live `+Regen kW` badge), Cryo Aerogel boil-off suppression (`-92%` heat-leak below `180 K`), PEM Hydrogen Fuel Cell (`+48 kW`), `-0.45 m` anchored crystal clusters, and `+0.022 m` tire-track decals.
- **Expanded SI Chemistry & Solvers:** 68 SI materials, 58 unique balanced reactions, Radix-2 FFT spectrum tab, Peng-Robinson EOS & Haber-Bosch Le Chatelier calculator, AgX/CAS post-processing, and `v1..v7 → v8` automatic save migration.

### Download & Install — Windows (x64)
1. Open [Release v18.36.2](https://github.com/namt72424-rgb/project-aetherforge-releases/releases/tag/v18.36.2) and download one of:
   - **`Project Aetherforge_18.36.2_x64-setup.exe` (NSIS Setup)** — Recommended for standard installation.
   - **`Project Aetherforge_18.36.2_x64_en-US.msi` (Windows Installer)** — Enterprise / MSI deployment.
2. Also download **`SHA256SUMS.txt`** from the same release to verify integrity before running.
3. Launch the installer and follow prompts (WebView2 Runtime is installed automatically if missing).

### Download & Install — Linux (x64)
1. Open [Release v18.36.2](https://github.com/namt72424-rgb/project-aetherforge-releases/releases/tag/v18.36.2) and download one of:
   - **`*.AppImage`** — Portable single-file executable (no root required).
   - **`*.deb`** — Native Debian / Ubuntu package (requires `libwebkit2gtk-4.1-0` and `libgtk-3-0`).
2. Also download **`SHA256SUMS.txt`** from the same release.
3. Run:
   ```bash
   # AppImage
   chmod +x ./Project\ Aetherforge_18.36.2_amd64.AppImage
   ./Project\ Aetherforge_18.36.2_amd64.AppImage

   # Debian / Ubuntu (.deb)
   sudo apt install ./Project\ Aetherforge_18.36.2_amd64.deb
   ```

### Android & Mobile Devices
Native installers currently target **Windows x64** and **Linux x64** only. **Android** (and other mobile devices) are supported via the **Web Demo mobile touch mode** at https://aetherforge-web-demo.pages.dev.

### Verify File Integrity (`SHA256SUMS.txt`)

**Windows (PowerShell):**
```powershell
$file = "Project Aetherforge_18.36.2_x64-setup.exe"
$actual = (Get-FileHash -Path $file -Algorithm SHA256).Hash.ToLower()
Write-Host "Actual SHA256: $actual"
Select-String -Path .\SHA256SUMS.txt -SimpleMatch $file
```

**Linux (Bash):**
```bash
sha256sum -c --ignore-missing SHA256SUMS.txt
```

### System Requirements
- **Windows:** Windows 10/11 (64-bit), GPU with WebGL2, WebView2 Runtime (auto-installed), 4 GB+ RAM (8 GB+ recommended).
- **Linux:** Ubuntu 22.04+ / Debian 12+ (64-bit), `libwebkit2gtk-4.1-0` and `libgtk-3-0`, GPU with WebGL2, 4 GB+ RAM (8 GB+ recommended).
- **Web Demo:** Modern Chromium, Firefox, or Safari with WebGL2 enabled.

---

## Tiếng Việt — Tải Xuống, Cài Đặt & Xác Minh

### Điểm Mới Trong A18.36.2 "HYPERFORGE APEX" (SemVer `18.36.2`)
- **Tăng cường bảo mật A18.36.2:** Bật làm rối mã Layer-3 cho **cả hai** bản build `dist-desktop` và `dist-web-demo` (`aetherforgeAppObfuscatorPlugin`), siết chặt CSP (`script-src 'self' 'wasm-unsafe-eval'`, `object-src 'none'`, `base-uri 'self'`, `form-action 'self'`) + HSTS/COOP/CORP/`X-Permitted-Cross-Domain-Policies`, bảo vệ LAN relay (`maxPayload: 2 MiB`, `MAX_PEERS = 32`, `MAX_ROOMS = 16`, origin allowlist, không wildcard CORS), vá lỗ hổng `minimatch` (`^11.0.33`, `0` lỗ hổng `npm audit`), giới hạn quyền GitHub Actions `contents: read` kèm kiểm tra `RELEASE_TAG`, quét secret trong `deploy-all.sh` và CI assert `0` `__AETHERFORGE_DEBUG__` / `0` `sourceMappingURL` trong `dist-desktop/`. Giữ nguyên `schemaVersion = 8`.
- **Bao gồm bản vá nóng A18.36.1 (Chồng lấn HUD & Hiệu năng hậu-spawn):** Triệt tiêu chồng lấn HUD trên `11/11` trạng thái desktop (`1280×720`) & `12/12` trạng thái mobile (`844×390`) và khắc phục đứng/timeout sau khi spawn (`2,028 ms → 131.1 ms/frame`, nhanh hơn `15.5×`).
- **45 Mô Hình Blender 4.0.2 `.glb` & VFX 3D (`3.738 MiB`):** 35 linh kiện, 7 VFX khối 3D (`shock_diamond`, `shockwave_torus`, `weld_starburst`, `vapor_cone`, `parachute_canopy`, `sonar_dome`, `geyser_vent`) cùng `char_engineer`, `tool_mechanic_gun`, `env_crystal_cluster` (SHA-256 khớp 45/45, `< 240 KiB` mỗi tệp).
- **Live Coach `[F6]` / `[?]` & Khung Xe Tập Đấu Dây:** 6 bước tương tác (`7.43%` màn hình) + nút 1-click **Tạo Khung Xe Tập Đấu Dây** để luyện nối dây / `Auto-Rig`.
- **Multi-Tool, Cờ-lê Động Lực, Gỡ Dây, Undo/Redo Đầy Đủ & Sequencer:** Súng đa năng `tool_mechanic_gun` PBR 6 vật liệu (có phản hồi giật recoil), Cờ-lê `[1]` đẩy xung lực `120–4200 N·s`, đấu dây A→B nối/gỡ, hoàn tác xóa linh kiện + dây đi kèm, Bearing/Piston Sequencer trong modal PLC, và gán nhanh `+5..+9` từ Catalog `[B]`.
- **Đa Vật Lý & Năng Lượng Sạch (`schemaVersion = 8`):** Wing-in-Ground-Effect (`1.0–1.35×` lực nâng), Phanh tái sinh (`η = 0.72` + huy hiệu `+Regen kW`), Cryo Aerogel giảm `-92%` bay hơi lạnh, Pin nhiên liệu PEM (`+48 kW`), neo tinh thể quặng `-0.45 m`, decal vệt lốp `+0.022 m`.
- **Hóa Học SI & Bộ Giải Số:** 68 vật liệu SI, 58 phản ứng cân bằng độc nhất, tab Phổ FFT Radix-2, máy tính Peng-Robinson & Haber-Bosch, hậu kỳ AgX/CAS, tự nâng cấp save `v1..v7 → v8`.

### Tải Xuống & Cài Đặt
- **Windows (x64):** Tải `Project Aetherforge_18.36.2_x64-setup.exe` (hoặc `.msi`) + `SHA256SUMS.txt` tại [Release v18.36.2](https://github.com/namt72424-rgb/project-aetherforge-releases/releases/tag/v18.36.2). Kiểm tra mã băm bằng `Get-FileHash`, sau đó chạy cài đặt (chọn *More info → Run anyway* nếu SmartScreen cảnh báo bản chưa ký số).
- **Linux (x64):** Tải `.AppImage` hoặc `.deb` + `SHA256SUMS.txt`, xác minh bằng `sha256sum -c --ignore-missing SHA256SUMS.txt`.
- **Android / Di động:** Chơi bản Web Demo hỗ trợ cảm ứng tại https://aetherforge-web-demo.pages.dev.

---

## Copyright & Proprietary Notice / Bản Quyền

`Copyright (c) 2026 Project Aetherforge. All Rights Reserved.`

Project Aetherforge is **proprietary closed-source software**. Redistribution, modification, reverse engineering, or decompilation of the Software or its compiled binaries is prohibited without prior express written permission. See [LICENSE](./LICENSE) for complete terms.

Project Aetherforge là **phần mềm đóng nguồn độc quyền**. Mọi hành vi sao chép, phân phối lại, chỉnh sửa hoặc dịch ngược phần mềm và tệp nhị phân khi chưa có sự cho phép bằng văn bản đều bị nghiêm cấm. Xem [LICENSE](./LICENSE) để biết đầy đủ điều khoản.

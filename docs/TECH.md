# เทคโนโลยีที่ใช้ / Tech stack

เอกสารนี้บอกว่าโปรเจกต์ใช้อะไร รุ่นไหน และใช้ทำอะไร
รุ่นด้านล่างคือรุ่นที่ lock ไว้ใน `src-tauri/Cargo.lock` และ `package-lock.json` (อัปเดตล่าสุด 2026-12-02)

## ภาพรวม

```
React UI (TypeScript, Vite)  ──invoke──▶  Rust backend (Tauri 2)  ──spawn──▶  yt-dlp ──▶ ffmpeg
        ▲                                        │
        └────────── events: queue-updated, item-progress, setup-progress
```

- Rust เป็นเจ้าของสถานะคิวทั้งหมด UI แค่ส่งคำสั่งและวาดตาม event
- แอพไม่ได้แก้หรือรวมโค้ด yt-dlp แต่เรียก yt-dlp เป็นโปรแกรมแยก แล้วอ่าน progress จาก stdout

## เครื่องมือ build

| เครื่องมือ | รุ่น | ใช้ทำอะไร |
|---|---|---|
| Rust (stable, MSVC) | 1.100 ขึ้นไป (`rust-version` ใน `Cargo.toml`) | คอมไพล์ backend |
| Rust edition | 2021 | |
| Visual Studio 2022 Build Tools (C++) | — | linker ของ Rust บน Windows |
| Xcode | 26 ขึ้นไป | linker บน macOS และ `actool` แปลง `icons/icon.icon` เป็น icon แบบ light/dark |
| Node.js | 26 (รุ่นที่ใช้ build จริง) | build หน้าจอ |
| Tauri CLI (`@tauri-apps/cli`) | 2.13 | build แอพและตัวติดตั้ง |
| NSIS | มากับ Tauri CLI | สร้างตัวติดตั้ง `setup.exe` (per-machine, x64) |
| PowerShell | 5.1 ขึ้นไป | `scripts/build-portable.ps1` แพ็ก portable zip |

## Backend — Rust crates

| Crate | รุ่น | ใช้ทำอะไร |
|---|---|---|
| `tauri` | 2.12.7 | framework แอพ desktop, หน้าต่าง, IPC |
| `tauri-build` | 2.7.6 | build script |
| `tauri-plugin-single-instance` | 2.5.5 | เปิดแอพซ้ำแล้วไปที่หน้าต่างเดิม ไม่รันคิวซ้ำ |
| `tauri-plugin-dialog` | 2.8.4 | หน้าต่างเลือกโฟลเดอร์ |
| `tauri-plugin-notification` | 2.8.1 | แจ้งเตือนเมื่อโหลดเสร็จ |
| `tauri-plugin-clipboard-manager` | 2.5.0 | อ่านลิงก์จาก clipboard ตอนหน้าต่างได้ focus |
| `tauri-plugin-opener` | 2.7.3 | เปิดโฟลเดอร์ / ไฟล์ / ลิงก์ |
| `tokio` | 1.54.1 | async runtime, รัน yt-dlp เป็น child process, timer |
| `reqwest` (rustls) | 0.12.28 | ดาวน์โหลด yt-dlp และ FFmpeg ตอนเปิดครั้งแรก และอัปเดต yt-dlp |
| `futures-util` | 0.3.34 | อ่าน response ทีละ chunk |
| `sha2` | 0.10.9 | เทียบ SHA-256 ของ yt-dlp (และ FFmpeg บน macOS) หลังโหลด |
| `zip` (deflate) | 2.6.1 | Windows: แตก `ffmpeg.exe` / `ffprobe.exe` จาก zip |
| `flate2` | 1.1.11 | macOS: แตก `ffmpeg` / `ffprobe` จาก gz |
| `serde`, `serde_json` | 1.0 | อ่าน/เขียน `queue.json`, `settings.json`, อ่าน JSON จาก yt-dlp |
| `uuid` | 1.29.3 | id ของแต่ละรายการในคิว |
| `windows-sys` | 0.59.0 | Windows: Job Object ให้ yt-dlp/ffmpeg ปิดตามเมื่อแอพปิดหรือ crash |
| `libc` | 0.2.191 | macOS: ปิด yt-dlp/ffmpeg ทั้ง process group, อ่านพื้นที่ว่างในดิสก์ |

## Frontend — npm packages

| Package | รุ่น | ใช้ทำอะไร |
|---|---|---|
| `react`, `react-dom` | 19.3.1 | หน้าจอ |
| `typescript` | 5.9.3 | type check (`tsc` รันก่อน build) |
| `vite` | 7.3.8 | dev server (port 1420) และ bundle |
| `@vitejs/plugin-react` | 5.2.0 | |
| `@tauri-apps/api` | 2.12.5 | `invoke` / `listen` (ต้องตรงกับ crate `tauri` 2.12) |
| `@tauri-apps/plugin-dialog`, `plugin-clipboard-manager` | 2.8.4, 2.5.0 | ฝั่ง JS ของ plugin |
| `@dnd-kit/core`, `@dnd-kit/sortable`, `@dnd-kit/utilities` | 6.3.1, 10.0.0, 3.2.2 | ลากสลับลำดับคิว |

ภาษา UI (ไทย/อังกฤษ) เขียนเองใน `src/i18n/` ไม่ได้ใช้ library

## โปรแกรมภายนอกตอนรัน

| โปรแกรม | มาจาก | หมายเหตุ |
|---|---|---|
| `yt-dlp.exe` / `yt-dlp_macos` | [yt-dlp/yt-dlp](https://github.com/yt-dlp/yt-dlp) releases | ตัวโหลดวิดีโอจริง หน้าตั้งค่าเช็คเวอร์ชันใหม่และอัปเดตให้ได้ |
| `ffmpeg.exe`, `ffprobe.exe` | [yt-dlp/FFmpeg-Builds](https://github.com/yt-dlp/FFmpeg-Builds) `win64-gpl` | Windows: รวมภาพ/เสียง, แปลง MP3, ฝัง subtitle |
| `ffmpeg`, `ffprobe` | [eugeneware/ffmpeg-static](https://github.com/eugeneware/ffmpeg-static) `b6.1.1` | macOS: หน้าที่เดียวกัน ล็อกรุ่นและ SHA-256 ไว้ใน `binaries.rs` เพราะ yt-dlp/FFmpeg-Builds ไม่มี build ของ macOS |
| Microsoft Edge WebView2 Runtime | Windows | แสดงหน้าจอ (Windows 11 มีมาให้) |

- แบบติดตั้ง: แอพโหลด yt-dlp และ FFmpeg ลง `%APPDATA%\io.github.ytdlpgui\bin` (Windows) หรือ `~/Library/Application Support/io.github.ytdlpgui/bin` (macOS) ตอนเปิดครั้งแรก
- แบบ portable: แนบมาใน `data\bin` แล้ว

## ของจาก Rust 1.100 ที่ใช้

Rust 1.100.0 ออก 2026-11-12, 1.100.1 ออก 2026-11-27 โปรเจกต์ต้องใช้ 1.100 ขึ้นไป

| ของใหม่ | ใช้ที่ไหน | ได้อะไร |
|---|---|---|
| `std::mem::DropGuard` | `Core::begin_update` (`src-tauri/src/queue.rs`) | สถานะ "กำลังอัปเดต yt-dlp" ถูกปลดเสมอเมื่อ guard ถูก drop แม้ command จะ return กลางทาง, panic หรือถูกยกเลิก คิวจึงไม่ค้างถาวร |
| `str::trim_prefix` | `error_summary` (`src-tauri/src/progress.rs`) | ตัด `ERROR:` ออกครั้งเดียว ไม่กินข้อความที่ขึ้นต้นด้วย `ERROR:` ซ้ำ ๆ |
| Cargo `global-min-publish-age` | `src-tauri/.cargo/config.toml` | ไม่ใช้ crate รุ่นที่เพิ่งออกไม่ถึง 3 วัน ลดความเสี่ยงจาก crate ที่ถูกแฮ็กแล้วยังไม่ถูก yank |
| Cargo lint `unused_dependencies` | เปิดเองโดยค่าเริ่มต้น | เช็คแล้วไม่มี dependency ที่ไม่ได้ใช้ |

ข้ามรุ่นใดรุ่นหนึ่งไปแบบชั่วคราว (เช่น ต้องการ patch ด่วน):

```powershell
$env:CARGO_RESOLVER_INCOMPATIBLE_PUBLISH_AGE = "allow"; cargo update -p <crate>
```

ของใหม่ที่ดูแล้วแต่ไม่ได้ใช้:

- `CommandExt::show_window` — แอพใช้ `CREATE_NO_WINDOW` ผ่าน `tokio::process::Command` อยู่แล้ว ซ่อนหน้าต่าง console ได้ครบ
- Never type `!`, Allocator API, `Vec::from_fn`, `bool::toggle` — ไม่มีจุดที่โค้ดดีขึ้นจริง

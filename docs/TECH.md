# เทคโนโลยีที่ใช้ / Tech stack

เอกสารนี้บอกว่าโปรเจกต์ใช้อะไร รุ่นไหน และใช้ทำอะไร
รุ่นด้านล่างคือรุ่นที่ lock ไว้ใน `src-tauri/Cargo.lock` และ `package-lock.json` (อัปเดตล่าสุด 2026-12-02)

## ภาพรวม

```
React UI (TypeScript, Vite)  ──invoke──▶  Rust backend (Tauri 2)  ──spawn──▶  yt-dlp.exe ──▶ ffmpeg.exe
        ▲                                        │
        └────────── events: queue-updated, item-progress, setup-progress
```

- Rust เป็นเจ้าของสถานะคิวทั้งหมด UI แค่ส่งคำสั่งและวาดตาม event
- แอพไม่ได้แก้หรือรวมโค้ด yt-dlp แต่เรียก `yt-dlp.exe` เป็นโปรแกรมแยก แล้วอ่าน progress จาก stdout

## เครื่องมือ build

| เครื่องมือ | รุ่น | ใช้ทำอะไร |
|---|---|---|
| Rust (stable, MSVC) | 1.100 ขึ้นไป (`rust-version` ใน `Cargo.toml`) | คอมไพล์ backend |
| Rust edition | 2021 | |
| Visual Studio 2022 Build Tools (C++) | — | linker ของ Rust บน Windows |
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
| `reqwest` (rustls) | 0.12.28 | ดาวน์โหลด yt-dlp และ FFmpeg ตอนเปิดครั้งแรก |
| `futures-util` | 0.3.34 | อ่าน response ทีละ chunk |
| `zip` (deflate) | 2.6.1 | แตก `ffmpeg.exe` / `ffprobe.exe` จาก zip และแตก exe ใหม่จาก portable zip ตอนอัปเดต |
| `sha2` | 0.10.9 | ตรวจ SHA-256 ของไฟล์อัปเดตแอพเทียบกับ `digest` ที่ GitHub ให้มา |
| `serde`, `serde_json` | 1.0 | อ่าน/เขียน `queue.json`, `settings.json`, อ่าน JSON จาก yt-dlp |
| `uuid` | 1.29.3 | id ของแต่ละรายการในคิว |
| `windows-sys` | 0.59.0 | Job Object ให้ yt-dlp/ffmpeg ปิดตามเมื่อแอพปิดหรือ crash, `ShellExecuteW` เปิดตัวติดตั้ง (ขอ UAC), รอโปรเซสเก่าปิดหลังอัปเดต portable |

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
| `yt-dlp.exe` | [yt-dlp/yt-dlp](https://github.com/yt-dlp/yt-dlp) releases | ตัวโหลดวิดีโอจริง อัปเดตจากในแอพได้ (`yt-dlp -U`) และอัปเดตเองเมื่อคิวว่าง |
| `ffmpeg.exe`, `ffprobe.exe` | [yt-dlp/FFmpeg-Builds](https://github.com/yt-dlp/FFmpeg-Builds) `win64-gpl` | รวมภาพ/เสียง, แปลง MP3, ฝัง subtitle |
| Microsoft Edge WebView2 Runtime | Windows | แสดงหน้าจอ (Windows 11 มีมาให้) |

- แบบติดตั้ง: แอพโหลด yt-dlp และ FFmpeg ลง `%APPDATA%\io.github.ytdlpgui\bin` ตอนเปิดครั้งแรก
- แบบ portable: แนบมาใน `data\bin` แล้ว

## ระบบอัปเดต (`src-tauri/src/updater.rs`)

ตรวจผ่าน GitHub API (ไม่ต้องใช้ token, จำกัด 60 ครั้ง/ชม. ต่อ IP ใช้ 3 ครั้งต่อการตรวจ) ตอนเปิดแอพ 10 วินาที แล้วทุก 6 ชั่วโมง

| ส่วน | ดูเวอร์ชันใหม่จาก | อัปเดตยังไง |
|---|---|---|
| แอพ | `releases?per_page=30` ของ repo นี้ (ข้ามแค่ draft เพราะ release ของ repo นี้เป็น pre-release ทั้งหมด) | โหลด `*_x64-setup.exe` หรือ `*_x64-portable.zip` ตรวจ SHA-256 กับ `digest` ของไฟล์ใน release แล้วติดตั้งเมื่อผู้ใช้กด |
| yt-dlp | `yt-dlp/yt-dlp` releases/latest เทียบกับ `yt-dlp --version` | `yt-dlp -U` |
| FFmpeg | `yt-dlp/FFmpeg-Builds` tag `latest` (`updated_at` ของ asset) เทียบกับ `bin\ffmpeg-build.txt` (ไม่มีไฟล์นี้ใช้วันที่ของ `ffmpeg.exe`) | โหลด zip ใหม่ เฉพาะเมื่อ build ใหม่กว่าของเดิม 30 วันขึ้นไป เพราะ build นี้ออกใหม่ทุกวัน |

- Changelog คือ release notes (`body`) ของทุกเวอร์ชันที่ใหม่กว่าตัวที่ติดตั้ง แสดง Markdown แบบง่ายด้วย React text ล้วน (ไม่ใช้ HTML จาก GitHub)
- แบบติดตั้ง: เปิด setup.exe ด้วย `/P /R /UPDATE` (passive, เปิดแอพใหม่ในสิทธิ์ผู้ใช้ปกติ, เก็บ shortcut/ข้อมูล) ผ่าน `ShellExecuteW` ให้ Windows ขอ UAC แล้วแอพปิดตัว
- แบบ portable: แตก `yt-dlp-GUI.exe` จาก zip, เปลี่ยนชื่อ exe ที่รันอยู่เป็น `.old` (Windows ยอม) วาง exe ใหม่แทน แล้วเปิดตัวใหม่ด้วย `--wait-for-pid` ให้รอตัวเก่าปิดก่อน ไม่งั้น single-instance จะส่งกลับไปหน้าต่างเดิม ตัวใหม่ลบ `.old` ตอนเริ่ม
- อัปเดต yt-dlp/FFmpeg ใช้ `Core::begin_update` เหมือนเดิม: ไม่ยอมทำถ้ามีการโหลดอยู่ และคิวไม่เริ่มงานใหม่จนกว่าจะเสร็จ ตัวเลือก "อัปเดตอัตโนมัติ" จึงรอจังหวะที่คิวว่างเอง
- ตัวเลือก: `autoCheckUpdates`, `autoUpdate` ใน `settings.json` (ค่าเริ่มต้นเปิดทั้งคู่) การติดตั้งแอพต้องกดเองเสมอ เพราะต้องปิดแอพและอาจขอ UAC

## Facebook / Instagram / TikTok / X และ browser extension

yt-dlp รองรับทั้ง 4 เว็บอยู่แล้ว (รวม reels และลิงก์สั้น `fb.watch`, `vm.tiktok.com`) แอพไม่ได้เขียนตัวโหลดเอง ปัญหาที่เจอจริงคือเว็บต้องล็อกอินหรือกันบอท จึงเพิ่มช่องทางรับลิงก์พร้อม cookies จาก browser

```
browser extension (extension/)  ──HTTP POST 127.0.0.1:47813──▶  bridge.rs  ──▶  sites::Jar (data/cookies/<site>.txt)
                                                                    │
                                                                    └──▶ คิว ──▶ yt-dlp --cookies <สำเนาต่อโปรเซส> --user-agent <ของ browser>
```

| ไฟล์ | หน้าที่ |
|---|---|
| `extension/` | MV3 (Chrome/Edge 121+, Firefox 121+) popup + เมนูคลิกขวา อ่าน cookies เฉพาะเว็บใน `SITES` ของเว็บเดียวกับลิงก์ |
| `src-tauri/src/bridge.rs` | HTTP server เขียนเองบน tokio (ไม่เพิ่ม crate) ฟัง 127.0.0.1 เท่านั้น ต้องมี `Authorization: Bearer <รหัสจับคู่>` และปฏิเสธ `Origin` ที่ไม่ใช่ `chrome-extension://` / `moz-extension://` ไม่ส่ง CORS header |
| `src-tauri/src/sites.rs` | แยกเว็บจาก host (กัน look-alike เช่น `facebook.com.evil.io`), เขียนไฟล์ Netscape cookie เฉพาะ domain ของเว็บนั้น, เก็บ/ลบต่อเว็บ |
| `ytdlp_args::Auth` | เพิ่ม `--cookies` / `--user-agent` ทั้งตอนอ่านข้อมูลและตอนโหลด |
| `progress::needs_login` | จับ error แบบต้องล็อกอิน: ไม่ retry (เดิม IG "rate-limit" ถูกนับเป็นเน็ตหลุด) และให้ UI แนะนำ extension |

- yt-dlp เขียน cookies กลับลงไฟล์ที่ได้รับ จึงให้แต่ละโปรเซสใช้สำเนาใน `tmp\` แล้วลบทิ้ง ไฟล์ที่เก็บไว้คงเป็นของที่ browser ส่งมา
- รหัสจับคู่สร้างตอนเปิดครั้งแรก (`bridgeToken` ใน `settings.json`) เปลี่ยนได้เฉพาะผ่านปุ่ม "สร้างรหัสใหม่" การบันทึกตั้งค่าจาก UI ไม่เขียนทับ
- ตัวติดตั้งรวม `extension/` ไว้ข้าง exe ผ่าน `bundle.resources`; portable zip copy ใส่โฟลเดอร์ `extension\`
- ทำไมไม่ใช้ `--cookies-from-browser`: Chrome/Edge บน Windows เข้ารหัส cookies แบบผูกกับแอพ (App-Bound Encryption) ทำให้โปรแกรมอื่นอ่านไม่ได้ และต้องปิด browser ก่อน extension ได้ cookies จาก browser API ตรงๆ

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

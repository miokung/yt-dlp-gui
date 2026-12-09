# yt-dlp GUI

**ภาษาไทย** | [English](README.en.md)

แอพ Windows หน้าตาเรียบง่ายสำหรับโหลดวิดีโอและเสียง ใช้ [yt-dlp](https://github.com/yt-dlp/yt-dlp) ทำงานเบื้องหลัง
วางลิงก์ กดเพิ่มเข้าคิว แล้วรอ ไม่ต้องพิมพ์คำสั่งใน command line

> โปรเจกต์นี้เป็น GUI ที่ไม่เป็นทางการ ไม่เกี่ยวข้องกับทีมพัฒนา yt-dlp

## ความสามารถ

- วางลิงก์ได้ทีละหลายลิงก์ (บรรทัดละลิงก์)
- เลือกโฟลเดอร์ที่จะบันทึกได้ แอพจำโฟลเดอร์ล่าสุดไว้ให้
- เลือกคุณภาพง่าย ๆ: วิดีโอดีที่สุด / 8K / 4K / 2K / 1080p / 720p / เสียง MP3 (คุณภาพ 2K ขึ้นไปมีคำเตือนขนาดไฟล์และพื้นที่ว่าง)
- คิวดาวน์โหลด **ลากสลับลำดับได้** และเปิดแอพใหม่คิวยังอยู่
- ปุ่มเริ่ม/หยุด ทีละรายการ หรือทั้งหมดพร้อมกัน
- **โหลดต่อจากเดิมได้** เมื่อกดหยุด เน็ตหลุด หรือปิดแอพกลางทาง
- เน็ตหลุดแล้วแอพลองใหม่เองอัตโนมัติ
- วางลิงก์ playlist แล้วแตกเป็นรายการทีละคลิป
- โหลด subtitle และฝังในไฟล์ (เปิด/ปิดได้ในตั้งค่า เลือกภาษาได้)
- เติมลิงก์จาก clipboard ให้อัตโนมัติเมื่อกลับมาที่แอพ
- แจ้งเตือน Windows เมื่อโหลดเสร็จ และปุ่มเปิดโฟลเดอร์ของไฟล์
- ตรวจหาอัปเดตเอง (ตอนเปิดแอพและทุก 6 ชั่วโมง) แอพอัปเดตตัวเองได้ในคลิกเดียว พร้อมแสดงว่ามีอะไรใหม่จาก GitHub Releases
- อัปเดต yt-dlp และ FFmpeg ให้เองตอนที่ไม่มีการโหลด (ปิดได้ในหน้าต่าง **อัปเดต**)
- โหลดวิดีโอ/reels จาก **Facebook, Instagram, TikTok และ X (Twitter)** ได้ และถ้าเว็บต้องล็อกอินหรือกันบอท ส่งลิงก์จาก browser ผ่าน extension แทนได้ ([ดูด้านล่าง](#facebook-instagram-tiktok-และ-x))
- เมนูภาษาไทย / อังกฤษ

## ติดตั้ง

มี 2 แบบให้เลือกในหน้า [Releases](../../releases) ทั้งคู่เป็น 64-bit (x64)

**แบบติดตั้ง** — `yt-dlp-GUI_x.y.z_x64-setup.exe` (ราว 3 MB)

1. เปิดไฟล์เพื่อติดตั้ง Windows จะถามสิทธิ์ผู้ดูแลระบบ เพราะแอพติดตั้งลง `C:\Program Files\yt-dlp GUI`
   ถ้า Windows เตือน ดูหัวข้อ [Windows บล็อกไฟล์ติดตั้ง](#windows-บล็อกไฟล์ติดตั้ง) ด้านล่าง
2. เปิดแอพครั้งแรก กด **ดาวน์โหลด** เพื่อโหลด yt-dlp และ FFmpeg (ราว 100 MB ครั้งเดียว)

รุ่นก่อน 0.2.0 ติดตั้งแยกตามผู้ใช้ ตัวติดตั้งรุ่นใหม่จะถอนรุ่นเก่าออกให้เอง คิวและการตั้งค่ายังอยู่

**แบบ portable** — `yt-dlp-GUI_x.y.z_x64-portable.zip` (ราว 155 MB)

1. แตก zip ไปไว้ที่ไหนก็ได้ที่เขียนไฟล์ได้ เช่น Desktop หรือ USB drive (ไม่ใช่ Program Files)
2. เปิด `yt-dlp-GUI.exe` ใช้ได้ทันที มี yt-dlp และ FFmpeg มาให้แล้ว ไม่ต้องติดตั้งและไม่ต้องโหลดเพิ่ม

ทุกอย่างเก็บในโฟลเดอร์ `data` ข้างตัวแอพ อย่าลบไฟล์ `portable.txt` เพราะแอพใช้ไฟล์นี้เพื่อรู้ว่าเป็นแบบ portable

ต้องใช้ Windows 10 หรือ 11 (64-bit) ที่มี Microsoft Edge WebView2 Runtime (Windows 11 มีมาให้แล้ว)

### Windows บล็อกไฟล์ติดตั้ง

ไฟล์ติดตั้งยังไม่ได้ sign ด้วย code signing certificate และยังมีคนโหลดไม่มาก
Windows SmartScreen จึงขึ้นหน้าจอสีฟ้า "Windows protected your PC" ตอนเปิดครั้งแรก
ไฟล์ไม่มีอันตราย โค้ดทั้งหมดอยู่ใน repo นี้ และเทียบ SHA-256 กับหน้า Releases ได้

เลือกวิธีใดวิธีหนึ่ง:

- กด **More info** แล้วกด **Run anyway**
- คลิกขวาที่ไฟล์ → **Properties** → ติ๊ก **Unblock** → **OK** แล้วเปิดไฟล์ใหม่
- เปิด PowerShell แล้วรัน (แก้ชื่อไฟล์ให้ตรงกับรุ่นที่โหลด):

  ```powershell
  Unblock-File "$env:USERPROFILE\Downloads\yt-dlp-GUI_x.y.z_x64-setup.exe"
  ```

ถ้าข้อความบอกว่า **Smart App Control** บล็อก และไม่มีปุ่ม Run anyway
แปลว่าเป็นอีกระบบหนึ่ง ข้ามทีละไฟล์ไม่ได้ ต้องปิด Smart App Control ทั้งระบบ
และเมื่อปิดแล้วจะเปิดกลับไม่ได้ถ้าไม่ติดตั้ง Windows ใหม่ จึงไม่แนะนำให้ปิดเพื่อแอพนี้

## วิธีใช้

1. คัดลอกลิงก์วิดีโอ แล้ววางในช่องด้านบน
2. เลือกโฟลเดอร์และคุณภาพ
3. กด **เพิ่มเข้าคิว** แอพเริ่มโหลดให้เอง
4. ลาก ⋮⋮ ด้านซ้ายของแต่ละรายการเพื่อสลับลำดับ
5. กด ⏸ เพื่อหยุด กด ▶ เพื่อโหลดต่อจากจุดเดิม

ถ้าเว็บไหนโหลดไม่ได้ ลองกด **อัปเดต → อัปเดต** ที่แถว yt-dlp ก่อน เว็บวิดีโอเปลี่ยนระบบบ่อย yt-dlp รุ่นใหม่มักแก้ให้แล้ว

## Facebook, Instagram, TikTok และ X

วางลิงก์โพสต์ วิดีโอ หรือ reels ได้เหมือนเว็บอื่น เช่น `facebook.com/reel/...`, `instagram.com/reel/...`, `tiktok.com/@.../video/...`, `x.com/.../status/...`

ถ้ารายการขึ้น error ว่าต้องล็อกอินหรือติดระบบกันบอท (มักเจอกับ Instagram และโพสต์ที่ไม่ public) ให้ส่งลิงก์จาก browser แทน
extension จะส่งลิงก์พร้อมการล็อกอิน (cookies) ของเว็บนั้นจาก browser ให้แอพโหลด แอพไม่ต้องเปิด browser เอง

ติดตั้ง extension (Chrome / Edge) ครั้งเดียว:

1. ในแอพ เปิด **ตั้งค่า → Browser extension** แล้วกด **เปิดโฟลเดอร์ extension**
2. ใน browser เปิด `chrome://extensions` (Edge: `edge://extensions`) แล้วเปิด **Developer mode**
3. กด **Load unpacked** แล้วเลือกโฟลเดอร์ที่เปิดไว้ในข้อ 1
4. กดไอคอน yt-dlp GUI บนแถบ browser แล้ววาง **รหัสจับคู่** จากหน้าตั้งค่าของแอพ

ใช้งาน: เปิดหน้าวิดีโอในเว็บที่ล็อกอินไว้ แล้วกดไอคอน extension → **ส่งไปโหลดในแอพ** หรือคลิกขวาที่ลิงก์/วิดีโอ → **Download with yt-dlp GUI**

เรื่องความปลอดภัย:

- extension อ่าน cookies เฉพาะ 4 เว็บนี้ และส่งเฉพาะ cookies ของเว็บเดียวกับลิงก์ที่ส่ง ลิงก์เว็บอื่นส่งแค่ URL
- ส่งไปที่แอพในเครื่องนี้เท่านั้น (`127.0.0.1:47813`) และต้องมีรหัสจับคู่ เว็บไซต์ทั่วไปเรียกแอพไม่ได้
- แอพเก็บการล็อกอินไว้ใน `cookies\` ในโฟลเดอร์ข้อมูลของแอพ และใช้กับลิงก์ของเว็บนั้นเท่านั้น ลบได้ที่ **ตั้งค่า → Browser extension → ลบทั้งหมด**
- cookies คือการล็อกอินของคุณ อย่าแชร์โฟลเดอร์ข้อมูลของแอพให้คนอื่น

## ไฟล์ของแอพเก็บที่ไหน

- แบบติดตั้ง: `%APPDATA%\io.github.ytdlpgui\`
- แบบ portable: โฟลเดอร์ `data\` ข้าง `yt-dlp-GUI.exe`

ข้างในมี:

- `bin\` — yt-dlp.exe, ffmpeg.exe, ffprobe.exe
- `queue.json` — คิวดาวน์โหลด
- `settings.json` — การตั้งค่า
- `cookies\` — การล็อกอินที่ได้จาก browser extension (ถ้าใช้)

## Build จาก source

ต้องมี:

- [Rust](https://rustup.rs/) (stable)
- [Node.js](https://nodejs.org/) 20 ขึ้นไป
- Visual Studio Build Tools พร้อม workload "Desktop development with C++"
- WebView2 (มีใน Windows 10/11 อยู่แล้ว)

```powershell
npm install
npm run tauri dev      # เปิดแอพโหมดพัฒนา
npm run tauri build    # สร้างตัวติดตั้ง .exe
```

ตัวติดตั้งอยู่ที่ `src-tauri/target/release/bundle/nsis/`

สร้าง portable zip (รันหลัง `npm run tauri build` สคริปต์จะโหลด yt-dlp และ FFmpeg มาใส่ให้):

```powershell
powershell -ExecutionPolicy Bypass -File scripts\build-portable.ps1
```

ไฟล์ zip อยู่ที่ `src-tauri/target/release/bundle/portable/`

รัน test ของส่วน Rust:

```powershell
cd src-tauri
cargo test
```

### โครงสร้างโปรเจกต์

- `src/` — หน้าจอ (React + TypeScript)
- `src-tauri/src/` — ส่วนหลังบ้าน (Rust): คิว, เรียก yt-dlp, อ่าน progress, ดาวน์โหลด yt-dlp/FFmpeg

รายการเทคโนโลยี รุ่น และหน้าที่ของแต่ละตัว ดูที่ [docs/TECH.md](docs/TECH.md) (ต้องใช้ Rust 1.100 ขึ้นไป)

แอพไม่ได้แก้หรือรวมโค้ดของ yt-dlp ไว้ในตัว แต่เรียก `yt-dlp.exe` เป็นโปรแกรมแยก แล้วอ่าน progress จาก output

## ขอบคุณ

แอพนี้ทำงานได้เพราะโปรเจกต์ open source เหล่านี้

- **[yt-dlp](https://github.com/yt-dlp/yt-dlp)** — หัวใจของแอพนี้ งานโหลดวิดีโอทั้งหมดทำโดย yt-dlp
  ขอบคุณทีมผู้พัฒนาและผู้ร่วมพัฒนา yt-dlp ทุกคนที่ดูแลเครื่องมือนี้มาอย่างต่อเนื่อง (license: [Unlicense](https://github.com/yt-dlp/yt-dlp/blob/master/LICENSE))
- **[FFmpeg](https://ffmpeg.org/)** — รวมภาพ/เสียง และแปลงเป็น MP3 (ใช้ build จาก [yt-dlp/FFmpeg-Builds](https://github.com/yt-dlp/FFmpeg-Builds))
- **[Tauri](https://tauri.app/)** — framework สำหรับสร้างแอพ desktop
- **[dnd kit](https://dndkit.com/)** — ระบบลากสลับคิว

yt-dlp และ FFmpeg ไม่ได้แนบมากับตัวติดตั้ง แอพดาวน์โหลดจาก GitHub Releases ทางการตอนเปิดใช้ครั้งแรก
แบบ portable แนบไฟล์ทางการของทั้งสองโปรเจกต์มาโดยไม่แก้ไข FFmpeg build นี้ใช้ license GPL v3
ดูรายละเอียดและที่มาของ source ได้ใน `THIRD-PARTY-NOTICES.txt` ใน zip

## ข้อควรรู้

- ผู้ใช้รับผิดชอบเรื่องลิขสิทธิ์และเงื่อนไขการใช้งานของเว็บต้นทางเอง โปรดโหลดเฉพาะเนื้อหาที่มีสิทธิ์
- live stream บางแบบโหลดต่อจากเดิมไม่ได้
- รุ่นนี้รองรับ Windows เท่านั้น

## License

[MIT](LICENSE)

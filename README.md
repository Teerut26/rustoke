# Rustoke 🎤

คาราโอเกะปาร์ตี้บนเดสก์ท็อป เขียนด้วย **Rust + egui** — ค้นหาเพลงและดึงเสียงจาก **YouTube Music** (ดัดแปลงจาก [ytm-rs](https://github.com/grapedjuice/ytm-rs)) ในโหมดคาราโอเกะ, เล่นวิดีโอ/วางลิงก์ผ่าน **YouTube InnerTube** (`innertube-rs`) พร้อมล็อกอินแบบ Smart TV, แยกเสียงร้อง/ดนตรีด้วย **Sherpa-ONNX (Spleeter 2-stems / UVR_MDXNET_9482)** หรือ **Demucs**, แสดง**เนื้อเพลงซิงค์**, ปรับคีย์/ความเร็ว/เสียงร้องได้ และให้เพื่อน ๆ สแกน **QR Code** เพื่อเพิ่มเพลงจากมือถือผ่านเว็บรีโมตที่เปิดผ่าน **Cloudflare Quick Tunnel**

รองรับ **Linux** และ **Windows**

---

## ฟีเจอร์

- **จอคาราโอเกะ (egui)**: ชื่อเพลง, ศิลปิน, ผู้เพิ่ม, คิวถัดไป, เนื้อเพลงซิงค์ไฮไลต์บรรทัดปัจจุบัน, แถบเวลา/seek
- **วิดีโอบน GPU**: แสดงผลและแปลงสีวิดีโอด้วย wgpu, ถอดรหัสด้วยฮาร์ดแวร์เมื่อเครื่องรองรับ, เลือก 360p/720p ได้ในหน้าตั้งค่า
- **เพิ่มเพลงจากโปรแกรมหลักได้เลย**: กดปุ่ม “＋ เพิ่มเพลง” บนหน้าจอหลัก (หรือปุ่มบนหน้า “พร้อมร้องเพลง”) เพื่อค้นหา YouTube หรือวางลิงก์แล้วเพิ่มเข้าคิวทันที โดยไม่ต้องใช้มือถือ (เครื่องหลักเพิ่มได้ไม่จำกัดจำนวน)
- **แผงควบคุม**: เล่น/หยุดชั่วคราว, เริ่มใหม่, ข้ามเพลง, ปรับคีย์ −6…+6 ครึ่งเสียง, ความเร็ว 0.50x–1.50x, สลับ **คาราโอเกะ (ตัดเสียงร้อง)** / **เสียงต้นฉบับ**, ปรับระดับเสียงร้องและเสียงรวม
- **เลือกโหมดต่อเพลงตอนเพิ่มเข้าคิว** (ทั้งหน้าจอหลักและเว็บมือถือ):
  1. **คาราโอเกะ** — ดาวน์โหลดเสียง, ตัดเสียงร้อง, ดึงเนื้อเพลงซิงค์ (โหมดเดิม)
  2. **วิดีโอ (ไม่ตัดเสียง)** — ค้นหา YouTube แบบเติมคำว่า `karaoke` ต่อท้ายอัตโนมัติ แล้ว**สตรีมวิดีโอตรงจาก YouTube** (ไม่ดาวน์โหลดไฟล์วิดีโอ) เล่นเสียงต้นฉบับ ไม่มีเนื้อเพลง ยังมีคิว/ปรับคีย์/ปรับความเร็วโดยภาพและเสียงซิงก์กัน
  3. **วิดีโอ (ตัดเสียงร้อง)** — เหมือนโหมด 2 แต่แยกเสียงร้องออกและเล่นภาพวิดีโอพร้อมเสียงดนตรี (ไม่มีเนื้อเพลง)
- **QR Code + Cloudflare Quick Tunnel**: เปิด `cloudflared tunnel --url http://127.0.0.1:<port>` อัตโนมัติ แล้วโชว์ QR ของลิงก์ `https://*.trycloudflare.com` มีปุ่มสลับเป็นลิงก์ Wi-Fi / LAN ได้ (แอปจำค่าที่เลือกล่าสุด)
- **เว็บรีโมตบนมือถือ (ภาษาไทย)**: ตั้งชื่อเล่น, ค้นหา YouTube หรือวางลิงก์, ดูคิว/เพลงกำลังเล่น, ลบและสลับเพลงของตัวเอง; เขียนด้วย React + Rust (WASM) รวมเป็นไฟล์ HTML เดียวฝังในไบนารี
- **รีโมตของเจ้าของเพลง**: ตอนเพลงของตัวเองเล่น มือถือกดหยุด/เล่นต่อ เริ่มใหม่ ข้าม และปรับคีย์ ความเร็ว เสียงร้องนำ จังหวะเนื้อเพลงได้
- **เลือกคีย์ก่อนถึงคิว**: ตั้งคีย์ตอนเพิ่มเพลง พอถึงคิวจะเริ่มด้วยคีย์นั้นเลย
- **นับถอยหลัง 3-2-1**: ก่อนเข้าเนื้อหลังอินโทรหรือช่วงดนตรียาว
- **จัดจังหวะเนื้อเพลงอัตโนมัติ**: หลังแยกเสียง ระบบเทียบเวลาเนื้อเพลงกับเสียงร้อง ถ้าเหลื่อมทั้งเพลงอย่างชัดเจน (ไม่เกิน ±60 วินาที) จะเลื่อนให้ก่อนเริ่มเล่น ถ้าไม่มั่นใจจะใช้เวลาเดิม
- **แก้จังหวะเอง**: กด “ตรงนี้” ตอนนักร้องเริ่มท่อน เพื่อจัดท่อนนั้นและท่อนถัดไปให้ตรง หรือเลื่อนทั้งเพลงทีละ 0.5 วินาที (สูงสุด ±10 วินาที) จากจอหลักหรือมือถือของเจ้าของเพลง
- **จัดการคิว**: คนร้องสลับลำดับเพลงของตัวเองได้; เจ้าภาพกด “เล่นถัดไป” แทรกเพลงได้จากจอหลัก โดยไม่นับเป็นรอบของเจ้าของเพลง
- **อีโมจิเชียร์**: ผู้ฟังส่งจากมือถือให้ลอยขึ้นจอพร้อมชื่อ (คนละครั้งต่อประมาณ 1 วินาที; ปิดได้ในหน้าตั้งค่า)
- **ประวัติเพลง**: เก็บข้ามวันใน `history.json` (500 รายการล่าสุด, เก็บแค่ข้อมูลเพลง ไม่เก็บไฟล์) กด “ร้องอีก” ได้ทั้งจอหลักและมือถือ; ล้างได้จากจอหลัก — ใครมีลิงก์รีโมตจะเห็นชื่อเพลงและชื่อคนร้อง 30 รายการล่าสุด
- **คิวแฟร์แบบสลับรอบ**: จำกัดเพลงต่อคน (ค่าเริ่มต้น 3 เพลง), คนที่ได้เล่นล่าสุดนานที่สุดได้เล่นก่อน, ภายในคิวของแต่ละคนเรียงตามลำดับที่เพิ่ม
- **ล็อกอิน YouTube แบบ Smart TV (ไม่ต้องใช้รหัสผ่าน)**: ในหน้าตั้งค่า กด “ล็อกอินด้วยโค้ดจาก TV” → เปิด `google.com/device` แล้วกรอกโค้ด → ระบบเก็บ OAuth token ของ YouTube on TV ไว้ใช้กับ InnerTube (client `TVHTML5`) โดยตรง ไม่แลกคุกกี้เว็บและไม่ใช้ yt-dlp
- **ค้นหาเพลงจาก YouTube Music (โหมดคาราโอเกะ)**: ค้นหาเพลง อัลบั้ม ศิลปิน หรือเพลย์ลิสต์ แล้วเปิดดูเพลงข้างในได้, เลื่อนลงเพื่อโหลดผลลัพธ์เพิ่ม และแก้คำที่พิมพ์ผิดให้
- **ดึงเสียงหลายทาง (โหมดคาราโอเกะ)**: ถ้า YouTube ปฏิเสธทางหนึ่งจะลองทางถัดไปเอง (ไฟล์เสียง → HLS → client สำรอง) โหมดนี้ไม่ใช้บัญชีที่ล็อกอิน เพลงที่จำกัดอายุหรือต้องล็อกอินจึงใช้ไม่ได้
- **โหมดวิดีโอและการอ่านลิงก์ใช้ `innertube-rs`**: เรียกผ่าน InnerTube ก่อนแบบไม่ต้องล็อกอิน (เลี่ยงบอทเกตของ yt-dlp) และจะลองใช้บัญชีที่ล็อกอินแบบ TV ให้เมื่อคำขอต้องล็อกอิน
- **แยกเสียง 2 stems**: `vocals.wav` + `instrumental.wav` แยกเก็บในแคชชั่วคราว — เลือก/พิมพ์ชื่อโมเดลได้ในแผงขวาของโปรแกรม (บันทึกไว้ใช้ครั้งถัดไป และมีผลกับเพลงถัดไปทันที) โดยค่าเริ่มต้นคือ **Spleeter 2-stems** และมี **UVR_MDXNET_9482** (ผ่าน Sherpa-ONNX) รวมถึงโมเดล Demucs (`htdemucs` ฯลฯ) ให้เลือกในเมนูเดียวกัน
- **เนื้อเพลงซิงค์**: ค้นพร้อมกันจาก BiniLyrics, LyricsPlus, Musixmatch, [LRCLIB](https://lrclib.net), NetEase, QQ Music, KuGou, Genie และ ALSong แล้วเลือกผลที่ตรงที่สุด ถ้ามีเวลาระดับคำจะไล่สีตามคำ — กดปุ่ม **เนื้อเพลง** เพื่อค้นหาเอง กรองตามแหล่ง หรือโหลดใหม่อัตโนมัติได้ (ทั้งเพลงที่เล่นอยู่และเพลงในคิว)
- **เสียง**: เล่นแบบเรียลไทม์ด้วย [Rubber Band Library](https://breakwater.com/rubberband/) (pitch/tempo อิสระต่อกัน, formant preserved) ผ่าน `cpal`
- **แคชชั่วคราวอัตโนมัติ**: ลบไฟล์เพลงทันทีเมื่อเล่นจบ/ข้าม/ลบ/ล้มเหลว และล้างแคชทั้งโฟลเดอร์ตอนเริ่มโปรแกรม; ไม่มีคลังเพลงถาวร

---

## สิ่งที่ต้องติดตั้ง

| โปรแกรม | ใช้ทำอะไร | หมายเหตุ |
|---|---|---|
| Rust (stable 1.95+) | คอมไพล์ Rustoke | <https://rustup.rs> |
| Node.js 22+ | build หน้าเว็บรีโมต (เฉพาะตอนคอมไพล์ ผู้ใช้แอปไม่ต้องมี) | <https://nodejs.org> — `cargo build` เรียก `npm` ให้เอง |
| `ffmpeg` | แปลงเสียงที่ดาวน์โหลดเป็น WAV สำหรับแยกเสียง | ใช้ตัวใน `PATH` (หรือ `RUSTOKE_FFMPEG`); ถ้าไม่พบ ระบบจะติดตั้งอัตโนมัติ |
| Sherpa-ONNX + โมเดล Spleeter 2-stems / UVR_MDXNET_9482 | แยกเสียงร้อง/ดนตรี (ค่าเริ่มต้น) | ระบบติดตั้งรันไทม์และดาวน์โหลดโมเดลให้อัตโนมัติในพื้นหลัง |
| `demucs` (+ `numpy`) | แยกเสียงร้อง/ดนตรี (ตัวเลือกเสริม) | ใช้เมื่อเลือกโมเดล Demucs; ต้องอยู่ใน `PATH` หรือกำหนด `RUSTOKE_DEMUCS` (ถ้าไม่พบ ระบบจะติดตั้งอัตโนมัติเมื่อเลือกใช้) |
| `cloudflared` | Cloudflare Quick Tunnel | ต้องอยู่ใน `PATH` (ไม่ใส่ก็ใช้ LAN แทนได้; ถ้าไม่พบ ระบบจะติดตั้งอัตโนมัติ) |
| ซอร์สบิลด์ | GCC/Clang, `libclang`, ALSA, X11/Wayland/GL | ดูด้านล่าง |

> **ติดตั้งอัตโนมัติ:** ถ้าแอปตรวจไม่พบรันไทม์/โมเดลแยกเสียงที่เลือก (ค่าเริ่มต้น Spleeter 2-stems ผ่าน Sherpa-ONNX) ffmpeg หรือ cloudflared (และไม่ได้ปิด tunnel) จะเริ่มติดตั้ง/ดาวน์โหลดให้เองในพื้นหลังทันที โดยไม่ต้องใช้สิทธิ์ผู้ดูแลระบบ — Sherpa-ONNX และโมเดลเก็บในโฟลเดอร์ข้อมูลแอป (`~/.local/share/rustoke` บน Linux, `~/Library/Application Support/rustoke` บน macOS, `%LOCALAPPDATA%\rustoke` บน Windows) และ Demucs (เมื่อเลือกโมเดล Demucs) จะถูกติดตั้งใน virtual environment ของแอป (`demucs-venv`) แสดงความคืบหน้า/ยกเลิกได้ทั้งใน GUI และหน้าเว็บรีโมต และพร้อมใช้งานทันทีเมื่อติดตั้งเสร็จ (Demucs ครั้งแรกจะดาวน์โหลด PyTorch ประมาณหลายร้อย MB)

### Ubuntu / Debian

```bash
sudo apt update
sudo apt install -y build-essential pkg-config clang libclang-dev \
  libasound2-dev libxkbcommon-dev libwayland-dev libx11-dev libgl1-mesa-dev \
  libxi-dev libxcursor-dev libxrandr-dev libxinerama-dev \
  ffmpeg python3 python3-venv

# Demucs (แนะนำแยก venv; ใช้ CPU torch เพื่อไม่ดาวน์โหลด CUDA ก้อนใหญ่)
python3 -m venv ~/.venvs/demucs
~/.venvs/demucs/bin/pip install --upgrade pip
~/.venvs/demucs/bin/pip install torch torchaudio --index-url https://download.pytorch.org/whl/cpu
~/.venvs/demucs/bin/pip install demucs numpy
# เพื่อให้ Rustoke เรียกเจอ: ใส่ PATH หรือกำหนด RUSTOKE_DEMUCS
echo 'export PATH="$HOME/.venvs/demucs/bin:$PATH"' >> ~/.bashrc
# ถ้ามี NVIDIA GPU ใช้ torch เวอร์ชัน CUDA แทน đểแยกเสียงเร็วขึ้น

# cloudflared: ติดตั้งตาม https://developers.cloudflare.com/cloudflare-one/connections/connect-networks/downloads/
# (หรือดาวน์โหลดไบนารีไปไว้ใน PATH)
```

> `rubberband-sys` ใช้ `bindgen` จึงต้องมี `libclang` ถ้าคอมไพล์แล้วหา libclang ไม่เจอ ให้ตั้ง `LIBCLANG_PATH` เช่น
> `export LIBCLANG_PATH=$(dirname "$(find /usr/lib /usr/local/lib -name 'libclang*.so*' 2>/dev/null | head -1)")`

### Windows (PowerShell)

1. ติดตั้ง **Rust (MSVC)** จาก rustup, **Visual Studio Build Tools** (Desktop development with C++), และ **LLVM** (ให้มี `libclang.dll`)
2. ติดตั้งเครื่องมือ (ตัวอย่างด้วย winget):

```powershell
winget install --id Gyan.FFmpeg -e
winget install --id Cloudflare.cloudflared -e
winget install --id Python.Python.3.12 -e
```

3. ติดตั้ง Demucs (CPU):

```powershell
py -m venv $env:USERPROFILE\demucs-venv
$env:USERPROFILE\demucs-venv\Scripts\python -m pip install --upgrade pip
$env:USERPROFILE\demucs-venv\Scripts\pip install torch torchaudio --index-url https://download.pytorch.org/whl/cpu
$env:USERPROFILE\demucs-venv\Scripts\pip install demucs numpy
# วิธีง่ายสุด: กำหนดตำแหน่ง demucs.exe ให้ Rustoke
$env:RUSTOKE_DEMUCS = "$env:USERPROFILE\demucs-venv\Scripts\demucs.exe"
# หรือเพิ่มเข้า PATH ถาวร
```

4. ตอนคอมไพล์ ให้ชี้ `libclang` ของ LLVM:

```powershell
$env:LIBCLANG_PATH = "C:\Program Files\LLVM\bin"
cargo build --release
.\target\release\rustoke.exe
```

> ครั้งแรกที่ใช้โมเดลใหม่ ระบบจะดาวน์โหลดรันไทม์/โมเดลให้อัตโนมัติ (ต้องต่ออินเทอร์เน็ต) — Spleeter 2-stems เร็วมาก, UVR_MDXNET_9482 คุณภาพสูงกว่าแต่ช้ากว่า, ส่วน Demucs จะดาวน์โหลดโมเดล `htdemucs` และใช้ CPU/เวลามากกว่า (ขึ้นกับเครื่อง)

---

## ไฟล์ติดตั้ง

push แท็ก `v*` (`./push-tag.sh`) แล้ว CI จะสร้างไฟล์เหล่านี้และอัปโหลดขึ้น Google Drive:

| ระบบ | ไฟล์ | วิธีติดตั้ง |
|---|---|---|
| macOS (Apple Silicon / Intel) | `rustoke-<ver>-macos-arm64.dmg` / `-x64.dmg` | เปิดแล้วลาก Rustoke ไปที่ Applications — แอปไม่ได้ notarize ครั้งแรกต้องไปกด “Open Anyway” ที่ System Settings → Privacy & Security |
| Debian / Ubuntu 22.04+ | `rustoke-<ver>-linux-x64.deb` | `sudo apt install ./rustoke-<ver>-linux-x64.deb` |
| Linux อื่น ๆ | `rustoke-<ver>-linux-x64.AppImage` | `chmod +x` แล้วรัน (บางดิสโทรต้องมี `libfuse2`) |
| Windows | `rustoke-windows-x64.exe` | รันได้เลย |

สคริปต์แพ็กเกจอยู่ใน `packaging/`

---

## วิธีรัน

```bash
cargo build --release
./target/release/rustoke
```

เปิดแล้ว:
1. รอแถบสถานะมุมขวาบนขึ้น **Cloudflare Tunnel ออนไลน์** และ QR Code ปรากฏบนแผงขวา
2. เพิ่มเพลงได้ 2 ทาง: กด **＋ เพิ่มเพลง** บนหน้าจอหลักเพื่อค้นหาหรือวางลิงก์ YouTube ในโปรแกรมเลย หรือให้เพื่อนสแกน QR → เปิดเว็บรีโมต → ตั้งชื่อเล่น → ค้นหาหรือวางลิงก์ YouTube → กดเพิ่มเข้าคิว
3. ระบบจะดาวน์โหลด → แยกเสียงด้วย Demucs → ดึงเนื้อเพลง → เล่นอัตโนมัติเมื่อพร้อม (ถ้าระหว่างรอเพลงแรกยังไม่มีอะไรเล่น จะขึ้นหน้าจอ "พร้อมร้องเพลง")

ปุ่มลัดบนหน้าจอหลัก: `Space` เล่น/หยุดชั่วคราว, `F11` เต็มจอ

### ตัวเลือก CLI

| ตัวเลือก | ความหมาย |
|---|---|
| `--headless` | รันเฉพาะเซิร์ฟเวอร์เว็บ + คิว + คุมเสียง (ไม่เปิดหน้าต่าง egui) เหมาะกับเครื่องที่ไม่มีจอหรือทดสอบ |
| `--no-tunnel` | ไม่เปิด Cloudflare Tunnel ใช้ LAN/localhost อย่างเดียว (QR จะชี้ไปที่ `http://<local-ip>:<port>`) |
| `--port <PORT>` | เปลี่ยนพอร์ตเว็บ (ค่าเริ่มต้น `8787`) |
| `--help` | แสดงวิธีใช้ |
| `--version`, `-V` | แสดงเลขเวอร์ชัน (มาจากแท็ก git ล่าสุด; ไฟล์ที่ build เองจะลงท้ายด้วย `-dev`) |

### ตัวแปรสภาพแวดล้อม

| ตัวแปร | ค่าเริ่มต้น | ความหมาย |
|---|---|---|
| `RUSTOKE_PORT` | `8787` | พอร์ตเซิร์ฟเวอร์เว็บรีโมต |
| `RUSTOKE_QUEUE_LIMIT` | `0` (ไม่จำกัด) | จำนวนเพลงสูงสุดต่อคนในคิว (ไม่นับเพลงที่กำลังเล่น/ล้มเหลว) ตั้งค่าในหน้าตั้งค่าได้ด้วย ถ้ากำหนดตัวแปรนี้จะใช้ค่านี้ตอนเปิดโปรแกรม |
| `RUSTOKE_FFMPEG` | `ffmpeg` | path/ชื่อคำสั่ง ffmpeg |
| `RUSTOKE_DEMUCS` | `demucs` | path/ชื่อคำสั่ง demucs |
| `RUSTOKE_CLOUDFLARED` | `cloudflared` | path/ชื่อคำสั่ง cloudflared |
| `RUSTOKE_DEMUCS_MODEL` | `spleeter-2stems` | ชื่อโมเดลแยกเสียง: `spleeter-2stems`, `uvr-mdxnet-9482` (Sherpa-ONNX) หรือชื่อโมเดล Demucs เช่น `htdemucs` (ถ้าตั้งไว้จะมากกว่าค่าที่เลือกและบันทึกจาก GUI) |
| `RUSTOKE_NO_TUNNEL` | – | `1` = ปิด tunnel เหมือน `--no-tunnel` |
| `RUSTOKE_RENDERER` | อัตโนมัติ | บังคับระบบแสดงผล `wgpu` หรือ `glow` (OpenGL) — ปกติใช้ wgpu (Metal/Vulkan/DX12) และสลับไป OpenGL เองเมื่อการ์ดจอไม่รองรับ |
| `RUSTOKE_DATA_DIR` | ตามระบบปฏิบัติการ | ตำแหน่งโฟลเดอร์ข้อมูลแอป/เครื่องมือที่ติดตั้งอัตโนมัติ |
| `RUSTOKE_NULL_AUDIO` | – | `1` = ใช้เสียงจำลอง (ไม่ต้องมีอุปกรณ์เสียง) สำหรับทดสอบ/เซิร์ฟเวอร์ |

---

## การทำงานโดยสรุป

```
มือถือ (สแกน QR)
   │  HTTP ผ่าน https://xxxx.trycloudflare.com
   ▼
cloudflared (Quick Tunnel) ──► axum web server 127.0.0.1:8787 (0.0.0.0)
                                      │  POST /api/search, /api/queue
                                      ▼
                         คิวแบบ round-robin ต่อคน (จำกัดต่อคน)
                                      │
             ┌────────────────────────┼─────────────────────────┐
             ▼                        ▼                         ▼
  YouTube Music + ffmpeg  Sherpa-ONNX / Demucs 2 stems    lyrics providers
     (input.wav)           (vocals.wav, instrumental.wav)  (synced/plain)
             └────────────────────────┴─────────────────────────┘
                                      ▼
                       Director เลือกเพลงถัดไปที่พร้อม
                                      ▼
                 egui จอคาราโอเกะ + เครื่องเสียง (cpal + Rubber Band)
                                      │
                               เล่นจบ/ข้าม → ลบไฟล์ทันที
```

### คิวและความเป็นธรรม

- โควตาคิวต่อคนปรับได้ที่ **ตั้งค่า → โควตาคิวของมือถือ** (ค่าเริ่มต้นคือไม่จำกัด) แต่ละคนระบุด้วย `client_id` ที่สุ่มเก็บใน `localStorage` ของเบราว์เซอร์ เพลงที่ล้มเหลวไม่นับและลบรายการได้ ส่วนเครื่องหลักเพิ่มได้ไม่จำกัดเสมอ และยังเข้าร่วมคิวแบบสลับรอบตามปกติ
- **เพิ่มจาก playlist**: วางลิงก์ playlist หรือ Mix ของ YouTube (ทั้งบนมือถือและเครื่องหลัก) แล้วเลือกเพิ่มทีละเพลงหรือ “เพิ่มทั้งหมด” แสดงได้สูงสุด 200 เพลง ลิงก์ที่มีทั้งวิดีโอและ playlist จะถามก่อน
- ระบบดาวน์โหลดและแยกเสียงตามลำดับที่จะได้ร้อง ครั้งละไม่กี่เพลง playlist ยาวจึงไม่ทำให้เพลงของคนอื่นต้องรอ
- เพิ่มเพลงเดิมซ้ำได้ทั้งจากเครื่องหลักและมือถือ แม้เพลงนั้นยังอยู่ในคิวหรือกำลังเล่น (มือถือนับรวมในโควตาต่อคนตามปกติ) ส่วน “เพิ่มทั้งหมด” ของ playlist จะเพิ่มเฉพาะเพลงที่ยังไม่ได้กดเพิ่มจากรายการนั้น
- ลำดับคิวคำนวณแบบ **round-robin**: เลือกเจ้าของคิวที่ "ได้เล่นล่าสุดนานที่สุด" ก่อน (ถ้ายังไม่เคยเล่นมาก่อน เรียงตามเวลาที่เพิ่มเพลง) ภายในคิวของคนคนเดียวกันเรียงตามลำดับที่เพิ่ม (FIFO)
- เจ้าของเพลงลบเพลงของตัวเองในคิว/รายการที่ล้มเหลวได้; เครื่องหลัก (หน้าจอ egui) ลบ/ข้ามเพลงใดก็ได้
- เว็บรีโมตควบคุมการเล่นได้เฉพาะเจ้าของเพลงที่กำลังเล่นอยู่ (จำจาก `client_id` ของเบราว์เซอร์; ระดับเสียงรวมปรับได้จากหน้าจอหลักเท่านั้น)

### ไฟล์และแคชชั่วคราว

- แคชอยู่ที่ `<temp>/rustoke/p<port>/cache/<song-id>/` (Linux: `/tmp/rustoke/p8787/cache/...`, Windows: `%TEMP%\rustoke\p8787\cache\...`)
- ระหว่างเตรียมเพลงจะมี `input.wav` แล้วเปลี่ยนเป็น `vocals.wav` + `instrumental.wav` (ลบโฟลเดอร์ `separated/` และ `input.wav` ทิ้ง)
- เมื่อเพลงเล่นจบ, ถูกข้าม, ถูกลบก่อนเล่น, หรือล้มเหลว → ลบโฟลเดอร์เพลงนั้นทันที และตอนเริ่มโปรแกรมจะล้างแคชของพอร์ตนั้นทิ้ง (ไม่เก็บคลังเพลงถาวร)
- ข้อจำกัด: เพลงยาวได้ไม่เกิน 20 นาที; แยกเสียงพร้อมกันได้ 1–4 เพลง ค่าเริ่มต้น 2 ปรับได้ในแผงตั้งค่าบนเครื่องหลัก (Demucs/UVR ใช้ซีพียูหนัก), ดาวน์โหลดพร้อมกันได้ 2 เพลง
- การตั้งค่าจาก GUI (เช่น โมเดลแยกเสียง) เก็บที่ `<app-data>/rustoke/settings.json` (`RUSTOKE_DATA_DIR` ถ้ากำหนด) — ครั้งแรกที่ใช้โมเดลใหม่ ระบบจะดาวน์โหลดรันไทม์/โมเดลให้อัตโนมัติ (ต้องต่ออินเทอร์เน็ต)

### เนื้อเพลง

- ถามทุกแหล่งพร้อมกันด้วยชื่อเพลง/ศิลปิน (ทำความสะอาดชื่อ YouTube เช่น `(Official Video)`, `| Lyrics`, `Artist - Song`) แหล่งที่ช้าเกิน 12 วินาทีจะถูกข้าม
- เลือกจากความตรงของชื่อเพลง ศิลปิน ความยาว และความละเอียดของเวลา (ทีละคำ > ทีละบรรทัด > ไม่ซิงค์) โดยไม่เลือกเพลงคนละชื่อให้อัตโนมัติ ถ้าไม่มีอะไรตรงจะค้น LRCLIB ด้วยชื่อคลิปดิบเป็นทางเลือกสุดท้าย
- ไม่ต้องสมัครหรือใส่ key แต่หลายแหล่งเป็นช่องทางไม่เป็นทางการ อาจหยุดตอบได้ทุกเมื่อ (หน้าค้นหาจะบอกว่าแหล่งไหนไม่ตอบ) ALSong ใช้ได้ผ่าน HTTP เท่านั้น ส่วน Musixmatch เก็บ token นิรนามไว้ในโฟลเดอร์ข้อมูลของแอป
- ถ้าไม่พบซิงค์จะแสดงเนื้อเพลงธรรมดา และถ้าไม่พบเลยจะขึ้นข้อความ "ไม่พบเนื้อเพลง"
- ในหน้าจอเล่นเพลง/คิว กดปุ่ม **เนื้อเพลง** เพื่อเปิดหน้าต่างค้นหา: แก้ชื่อเพลง/ศิลปินเอง กรองตามแหล่ง หรือกด **เลือกให้อัตโนมัติ**

### เสียง

- โหลด `instrumental.wav` + `vocals.wav` เข้าหน่วยความจำ, resample เป็น sample rate ของอุปกรณ์ (Catmull-Rom), ผสมตามสัดส่วนเสียงร้อง (`vocal_gain` 0 = คาราโอเกะ, 1 = ต้นฉบับ)
- Rubber Band แบบ realtime (R3/Finer + Formant Preserved) ทำหน้าที่ pitch shift และ time stretch อิสระต่อกัน
- ถ้าไม่พบอุปกรณ์เสียงเอาต์พุต จะ fallback เป็นโหมด null audio (คิว/เวลาเดินต่อแต่ไม่มีเสียง) พร้อมแจ้งเตือนบนหน้าจอ

### ช่องโหว่/ข้อควรระวัง

- Quick Tunnel เป็นลิงก์สาธารณะแบบสุ่มใหม่ทุกครั้งที่เปิดแอป และปิดเมื่อปิดแอป — ใครมีลิงก์ก็เพิ่มเพลงได้ (ไม่มีรหัสผ่าน) เหมาะกับงานปาร์ตี้ในบ้าน/วงแคบ
- ถ้า Cloudflare ใช้งานไม่ได้ (เช่น เครือข่ายบล็อก QUIC/UDP) ระบบจะลองใหม่เรื่อย ๆ และแสดง QR แบบ LAN (`http://<ip>:<port>`) แทนเมื่อตรวจพบว่า tunnel ใช้ไม่ได้ — มือถือต้องอยู่ Wi-Fi เดียวกันและไฟร์วอลล์ต้องเปิดพอร์ตนั้น
- วิดีโอ YouTube บางคลิปอาจเล่น/ดาวน์โหลดไม่ได้ถ้าต้องล็อกอิน จำกัดอายุ หรือถูกจำกัดตามภูมิภาค/IP ระบบจะแสดงข้อผิดพลาดในรายการ "เพิ่มเพลงไม่สำเร็จ" พร้อมแนะนำให้ไปล็อกอินในหน้าตั้งค่า — เมื่อล็อกอินแบบ Smart TV แล้ว ระบบจะส่ง OAuth token ของ YouTube on TV (`Authorization: Bearer`) ให้ InnerTube โดยตรง และจะลองแบบไม่ล็อกอินให้อีกทางสำหรับคลิปสาธารณะ
- ข้อมูลล็อกอินเก็บในโฟลเดอร์ข้อมูลแอป (`youtube_oauth.json`, สิทธิ์ 600 บน Unix) — ห้ามแชร์ไฟล์นี้ และใช้บัญชีสำรองสำหรับดาวน์โหลดจะปลอดภัยกว่า; เซสชันอาจหมดอายุ/ถูกเพิกถอนได้ ให้กดล็อกอินใหม่อีกครั้ง
- ครั้งแรกของแต่ละโมเดลต้องอินเทอร์เน็ตสำหรับดาวน์โหลดรันไทม์/โมเดล; Spleeter 2-stems เร็ว (เร็วกว่าเวลาจริงหลายเท่า), UVR_MDXNET_9482 ช้ากว่าเล็กน้อย, ส่วน Demucs บน CPU ล้วนใช้เวลาประมาณความยาวเพลงหรือมากกว่า

---

## โครงสร้างโค้ด

| ไฟล์ | หน้าที่ |
|---|---|
| `src/main.rs` | parse CLI, เริ่ม audio host, pre-bind พอร์ต, รัน tokio runtime (server + tunnel + director) และเปิด eframe หรือโหมด headless |
| `src/config.rs` | ค่าเริ่มต้น, parse CLI/env, ตำแหน่งแคชตามพอร์ต |
| `src/model.rs` | `Song`, `SongStatus`, `Lyrics`, `SearchResult` |
| `src/lyrics/` | ค้นและเลือกเนื้อเพลง (`mod.rs`), แหล่งเนื้อเพลง (`providers/`), อ่าน LRC/TTML/ทีละคำ (`lrc.rs`, `timing.rs`), จับคู่ชื่อเพลง (`matching.rs`) |
| `src/ytm/` | YouTube Music สำหรับโหมดคาราโอเกะ ดัดแปลงจาก ytm-rs: ค้นหาและเปิดอัลบั้ม/ศิลปิน/เพลย์ลิสต์ (`mod.rs`, `parse.rs`), เรียก API (`api.rs`), ดึงเสียงหลายทาง (`player.rs`) |
| `src/youtube/` | ค้นหาวิดีโอ/อ่านลิงก์ YouTube ผ่าน `innertube-rs` (`mod.rs`), เลือกสตรีม (`streams.rs`), ดาวน์โหลดเสียง + แปลงเป็น WAV ด้วย ffmpeg (`download.rs`) |
| `src/youtube_auth/` | ล็อกอิน YouTube แบบ Smart TV: สถานะและ client ที่ล็อกอิน (`mod.rs`), device code (`oauth.rs`), เก็บ OAuth token (`tokens.rs`) |
| `src/media.rs` | แยกเสียง 2 stems (Sherpa-ONNX Spleeter/UVR และ Demucs), ตรวจ dependency, helper รันคำสั่ง |
| `src/video.rs` | ถอดรหัสวิดีโอด้วย ffmpeg ให้ตรงกับเวลาเพลง |
| `src/installer/` | ติดตั้งอัตโนมัติ: ลำดับงาน/สถานะ (`mod.rs`), `sherpa.rs`, `demucs.rs`, `cloudflared.rs`, ตำแหน่งไฟล์ (`paths.rs`), ดาวน์โหลด/แตกไฟล์/รันคำสั่ง (`process.rs`) |
| `src/state/` | `Shared` (`mod.rs`), คิว round-robin (`queue.rs`), คำสั่งควบคุม (`control.rs`), ประวัติ (`history.rs`), อีโมจิ (`reactions.rs`), เตรียมเพลง (`pipeline.rs`), ควบคุมการเล่น (`director.rs`), DTO ของ API/GUI (`dto.rs`), `deps.rs`, `lyrics.rs`, `youtube.rs` |
| `src/audio/` | `EngineHandle` + Rubber Band realtime (`engine.rs`), ส่งเสียงออกผ่าน cpal/null audio (`output.rs`, `consumer.rs`), decode/resample (`decode.rs`), `snapshot.rs` |
| `src/server.rs` | axum routes: `/`, `/api/state`, `/api/search`, `/api/collection`, `/api/queue`, `/api/remove`, `/api/install/*` |
| `src/tunnel.rs` | supervisor ของ `cloudflared tunnel --url ...` + parse URL + reconnect |
| `src/gui/` | หน้าจอ egui: หน้าต่างหลัก (`mod.rs`), จอเนื้อเพลง/วิดีโอ (`stage.rs`), หน้าว่าง (`idle.rs`), แผงคิว/QR/ตั้งค่า (`*_panel.rs`), หน้าต่างย่อย (`*_dialog.rs`), เปิดหน้าต่าง/เลือก wgpu หรือ OpenGL (`window.rs`), แปลงสีวิดีโอบน GPU (`yuv.rs`), ปุ่มและกรอบที่ใช้ร่วมกัน (`widgets.rs`), ฟอนต์/ธีม (`theme.rs`) |
| `src/util.rs` | helper เล็ก ๆ ที่ใช้ร่วมกัน (ตัด ANSI, หาไฟล์, ตัดข้อความ) |
| `web/src/` | หน้าเว็บรีโมตมือถือ: React + TypeScript + Vite + Lucide (แสดงผลอย่างเดียว) |
| `web/wasm/` | ตรรกะของเว็บรีโมต (สถานะ, เรียก API, ข้อความ) เป็น Rust คอมไพล์เป็น WASM |
| `build.rs` | build `web/` เป็นไฟล์ HTML เดียวแล้วฝังในไบนารี |
| `assets/` | ฟอนต์ Noto Sans Thai (Regular/Bold) และ NOTICE |

### HTTP API (ใช้โดยเว็บรีโมต)

| Method & Path | Body/Query | คำตอบ |
|---|---|---|
| `GET /` | – | หน้าเว็บรีโมต |
| `GET /api/state?client_id=...` | – | สถานะคิว (เรียงแบบ round-robin), เพลงกำลังเล่น, เพลงของฉันที่ล้มเหลว, สถานะ tunnel/deps |
| `POST /api/search` | `{"q":"ชื่อเพลง","mode","kind"}` หรือ `{"more","kind"}`; `kind` = `songs` / `albums` / `artists` / `playlists` (เฉพาะโหมดคาราโอเกะ) | `{"results","collections","more","spelling"}` (แคช 5 นาที); ส่ง `more` กลับมาเพื่อขอหน้าถัดไป |
| `POST /api/collection` | `{"kind","id"}` | เพลงในอัลบั้ม/ศิลปิน/เพลย์ลิสต์ที่ค้นเจอ |
| `POST /api/queue` | `{"client_id","name","video_id","title","artist","duration_secs","mode","query"}` หรือ `{"client_id","name","url","mode"}` | `{"ok":true,"id":"..."}` (ตรวจชื่อ, ลิมิต, URL YouTube; `mode` = `karaoke` / `video` / `video_karaoke`; `key` = −6…+6; `exact: true` = ใช้ `video_id` นี้ตรง ๆ; โหมดวิดีโอจะค้นหา `<query> karaoke` แล้วสตรีมวิดีโอแรกให้อัตโนมัติ) |
| `POST /api/remove` | `{"client_id","song_id"}` | ลบเพลงของตัวเองในคิว/รายการล้มเหลว |
| `POST /api/control` | `{"client_id","song_id","action","step"}`; `action` = `play` / `pause` / `restart` / `skip` / `key` / `speed` / `vocal` / `lyrics`, `step` = `-1` หรือ `1` | ควบคุมเพลงของตัวเองที่กำลังเล่น |
| `POST /api/reorder` | `{"client_id","song_id","up"}` | สลับลำดับเพลงของตัวเองในคิว |
| `POST /api/react` | `{"client_id","name","kind"}`; `kind` = `clap` / `heart` / `fire` / `laugh` / `party` | ส่งอีโมจิขึ้นจอ |
| `POST /api/install/retry`, `POST /api/install/cancel` | `{}` | เริ่ม/ยกเลิกการติดตั้งเครื่องมืออัตโนมัติ |

---

## การทดสอบ

```bash
cargo test                 # unit tests (คิว, LRC parser, resampler, realtime stretcher, ฯลฯ)
cargo test live_fetch_yellow_has_synced_lyrics -- --ignored --nocapture   # ทดสอบเรียกแหล่งเนื้อเพลงจริง
cargo test live_every_provider -- --ignored --nocapture             # ดูว่าแต่ละแหล่งยังตอบอยู่ไหม
cargo test live_search_resolve_and_download_audio -- --ignored --nocapture  # ทดสอบค้นหา/ดาวน์โหลด YouTube จริง
cargo test live_search_pages -- --ignored --nocapture       # ค้นหา YouTube Music จริง
cargo test live_every_route -- --ignored --nocapture        # ดึงเสียงจริงครบทุกทาง
cargo test --manifest-path web/wasm/Cargo.toml   # ตรรกะของเว็บรีโมต
```

แก้หน้าเว็บรีโมตแบบเห็นผลทันที: เปิดแอปไว้ แล้วรัน `npm run dev` ใน `web/` (ส่ง `/api` ไปที่พอร์ต 8787; แก้ Rust ใน `web/wasm` ต้องรันใหม่)

ทดสอบโหมดไม่มีหน้าจอ/ไม่มีอุปกรณ์เสียง:

```bash
RUSTOKE_NULL_AUDIO=1 ./target/debug/rustoke --headless --no-tunnel --port 18787
curl "http://127.0.0.1:18787/api/state?client_id=demo"
```

## สัญญาอนุญาต

- โปรเจกต์นี้ใช้สัญญาอนุญาต **GPL-3.0-only** (ดู `LICENSE`) เนื่องจาก `src/ytm/` ดัดแปลงจาก [ytm-rs](https://github.com/grapedjuice/ytm-rs) (GPL-3.0-only) และลิงก์กับ Rubber Band Library (GPL v2+)
- ฟอนต์ Noto Sans Thai อยู่ภายใต้ SIL Open Font License 1.1 (ดู `assets/NOTICE.txt`)

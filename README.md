<div align="center">
  <img src="docs/logo.png" width="128" height="128" alt="Myosotis">

# Myosotis

**Server Minecraft viết bằng Rust để xây dựng minigame trên thiết bị ARM và PC cấu hình yếu.**

[Giới thiệu](#myosotis-hiện-có-gì) · [Cách chạy](#cách-chạy) · [Hình ảnh](#hình-ảnh)
</div>

Myosotis là dự án server Minecraft Java Edition tập trung vào những trò chơi nhỏ:
một sảnh chung, các vòng đấu ngắn và luật chơi có thể mở rộng bằng Rust.
Dự án hướng đến việc tận dụng TV box ARM, máy tính cũ và những thiết bị có
CPU/RAM hạn chế để tổ chức minigame trong nhóm bạn. Myosotis hiện hỗ trợ **Java Edition 26.3 / protocol 777**.

> [!IMPORTANT]
> Myosotis chỉ triển khai phần giao thức Minecraft và các tính năng cần thiết
> cho minigame. Dự án không phù hợp nếu bạn cần một server vanilla hoặc
> server đầy đủ tính năng của Minecraft.

## Myosotis hiện có gì?

- **Minigame:** TNT Run, sơn sàn, ghi nhớ màu và nhiều trò khác.
- **Sảnh chung:** menu hoạt động, parkour và gacha.
- **Chơi cùng bạn bè:** chat tiếng Việt, bảng điểm và thông báo kết quả.
- **Playlist tùy chọn:** chọn các trò và thứ tự luân phiên.

Xem [luật của từng minigame](docs/games.md).

## Tại sao có thể chạy trên thiết bị yếu?

Ở chế độ mặc định **prebaked**, Myosotis tạo sẵn bản đồ khi build và nhúng
dữ liệu nhị phân vào chương trình. Khi một bản đồ được dùng lần đầu trong
mỗi phiên chạy server, dữ liệu được đưa vào bộ nhớ dùng chung và giữ lại để
tái sử dụng. Thiết bị chạy server không phải dựng lại bản đồ cho từng người chơi.

Ngoài ra, server chỉ xử lý các tính năng phục vụ minigame, dùng lại buffer
gói tin và chạy trực tiếp bằng mã máy Rust. Những lựa chọn này giúp giảm
khối lượng xử lý và hạn chế việc sao chép dữ liệu.

Myosotis có thể build cho **ARMv7 32-bit**, như Rockchip RK3229 chạy Linux ARMv7.
Bản đồ tạo sẵn giúp giảm công việc cho CPU. Số người chơi phù hợp vẫn cần
được kiểm tra trên thiết bị thực tế.

> [!NOTE]
> Chế độ runtime cũng có sẵn: bản đồ được tạo khi dùng lần đầu rồi lưu lại.
> Với các thiết bị yếu, bạn có thể dùng chế độ `prebaked` mặc định.

## Cách chạy

### Từ mã nguồn

Cần Linux và Rust/Cargo. Dự án đã được kiểm tra với Rust 1.89.0.
Mở terminal tại thư mục chứa Cargo.toml:

```bash
# Kiểm tra đủ tài nguyên bản đồ và giao thức
cargo xtask assets

# Chạy bản tối ưu, mặc định dùng map tạo sẵn
cargo run --release -- --listen 127.0.0.1:25565 --game color,paint --max-players 10 --stats
```

Trong Minecraft, chọn **Multiplayer → Direct Connection** và nhập
`127.0.0.1:25565`.

### Từ binary đã build

Giải nén gói phù hợp với kiến trúc hệ điều hành, mở terminal trong thư mục đó:

```bash
chmod +x myosotis
./myosotis --listen 192.168.1.xxx:25565 --game rally,tnt --max-players 10 --stats
```

Thay `192.168.1.xx` bằng IPv4 LAN của máy chạy server. Bạn bè trong cùng mạng
kết nối đến địa chỉ đó. Binary đã nhúng tài nguyên nên không cần thư mục
assets bên cạnh khi chạy.

### Một số lệnh thường dùng

```bash
# Xem danh sách trò và trợ giúp
./myosotis --list
./myosotis --help

# Chạy toàn bộ trò
./myosotis --listen 192.168.1.xxx:25565 --game all --stats

# Chỉ chạy TNT Run
./myosotis --listen 192.168.1.xxx:25565 --game tnt --max-players 10
```

| Tùy chọn | Ý nghĩa |
| --- | --- |
| `--listen IPv4:PORT` | Địa chỉ LAN riêng hoặc loopback; mặc định 127.0.0.1:25565 |
| `--game all` hoặc `--game rally,tnt` | Chọn trò và thứ tự playlist |
| `--max-players N` | Giới hạn người chơi, mặc định 50; cho phép 1–128 |
| `--stats` | Hiện số người online, TPS và khoảng cách giữa các tick |

Trong game, dùng **T** để chat và các lệnh `/menu`, `/parkour`,
`/gacha`, `/arena`, `/lobby` để mở hoạt động hoặc chuyển khu vực.

> [!IMPORTANT]
> Bản hiện tại dành cho LAN tin cậy, chạy offline và chưa xác thực tài khoản Minecraft.
> Điểm, xu và trạng thái chơi nằm trong RAM.

## Hình ảnh

### Sảnh Myosotis

> 📷

<!-- ![Sảnh và menu Myosotis](docs/screenshots/lobby.png) -->

### Minigame

> 📷

<!-- ![Một vòng minigame trên Myosotis](docs/screenshots/minigame.png) -->

### Bảng điểm và kết quả

> 📷

<!-- ![Bảng điểm và kết quả vòng chơi](docs/screenshots/scoreboard.png) -->

## Phát triển và build cho ARM

```bash
rustup component add rustfmt
cargo fmt --all
cargo xtask check

# Build và đóng gói cho RK3229 / Linux ARMv7
rustup target add armv7-unknown-linux-musleabihf
cargo xtask package armv7-unknown-linux-musleabihf prebaked
```

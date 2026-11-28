# Guessing Number Game

Trò chơi đoán số trên terminal, được viết bằng Rust. Chương trình chọn ngẫu nhiên một số từ **1 đến 100** và đưa ra gợi ý sau mỗi lần đoán cho đến khi bạn tìm được đáp án.

## Yêu cầu

- Rust stable mới nhất và Cargo, có thể cài qua [rustup](https://rustup.rs/).
- Terminal để chạy chương trình và nhập số.

Dự án sử dụng Rust edition 2024 và thư viện `rand` phiên bản `0.10.4`.

## Cài đặt và chạy

```sh
git clone https://github.com/NhatHaoDev3324/rust261129-guessing-number-game.git
cd rust261129-guessing-number-game
cargo run --locked
```

Cargo tự tải các dependency cần thiết trong lần chạy đầu tiên.

Chỉ biên dịch, không chạy trò chơi:

```sh
cargo build --locked
```

Kiểm tra biên dịch:

```sh
cargo check --locked
```

## Cách chơi

1. Nhập một số nguyên từ **1 đến 100**, rồi nhấn Enter.
2. Dựa vào phản hồi để điều chỉnh lần đoán tiếp theo:
   - `Too low!`: số bạn nhập nhỏ hơn đáp án.
   - `Too high!`: số bạn nhập lớn hơn đáp án.
3. Khi đoán đúng, chương trình hiển thị `Correct!`, `You won!` và tổng số lần đoán hợp lệ, sau đó kết thúc.

Dữ liệu không phải số nguyên không âm hoặc vượt giới hạn kiểu `u32` sẽ bị từ chối. Các số ngoài khoảng 1–100 cũng bị từ chối. Những lần nhập không hợp lệ **không được tính** vào tổng số lần đoán.

Nhấn **Ctrl+C** để dừng trò chơi trước khi đoán đúng.

## Cấu trúc dự án

```text
.
├── Cargo.toml          # Thông tin package và dependency
├── Cargo.lock          # Các phiên bản dependency được khóa
├── README.md           # Hướng dẫn dự án
└── src/
    ├── main.rs         # Điểm khởi chạy và hiển thị lỗi ứng dụng
    └── utils/
        ├── mod.rs      # Khai báo các module tiện ích
        ├── game.rs     # Sinh số bí mật, so sánh và đếm lượt đoán
        └── input.rs    # Hiển thị lời nhắc và đọc dữ liệu từ terminal
```

Tên package trong `Cargo.toml` hiện là `rust261128-guessing-number-game`, khác với tên repository `rust261129-guessing-number-game`. Các lệnh Cargo ở trên được chạy từ thư mục gốc của repository.

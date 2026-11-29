use crate::{output, run, Result};
use std::io::{self, Write};

const TYPES: &[&str] = &[
    "feat", "fix", "chore", "docs", "refactor", "perf", "test", "ci", "build", "style",
];

fn prompt(label: &str) -> Result<String> {
    print!("{label}");
    io::stdout().flush()?;

    let mut input = String::new();

    if io::stdin().read_line(&mut input)? == 0 {
        return Err("Đã đóng đầu vào; hủy thao tác.".into());
    }

    Ok(input.trim().to_owned())
}

pub fn commit() -> Result<()> {
    let branch = output("git", &["symbolic-ref", "--short", "HEAD"])?;
    let branch = branch.trim();

    output("git", &["remote", "get-url", "origin"])?;

    let staged = output("git", &["diff", "--cached", "--name-only"])?;

    if staged.trim().is_empty() {
        return Err("Chưa chọn file để commit. Chạy git add <file> trước.".into());
    }

    println!("Các thay đổi sẽ được commit:");
    run("git", &["diff", "--cached", "--stat"])?;

    println!("\nChọn loại commit:");

    for (index, kind) in TYPES.iter().enumerate() {
        println!("{}. {kind}", index + 1);
    }

    let selected = prompt("\nSố thứ tự: ")?
        .parse::<usize>()
        .map_err(|_| "Hãy nhập số thứ tự hợp lệ.")?;

    let kind = selected
        .checked_sub(1)
        .and_then(|index| TYPES.get(index))
        .ok_or("Loại commit không hợp lệ.")?;

    let scope = prompt("Phạm vi, ví dụ lobby/network (Enter để bỏ qua): ")?;

    if !scope.chars().all(|character| {
        character.is_ascii_alphanumeric() || matches!(character, '-' | '_' | '/' | '.')
    }) {
        return Err("Phạm vi chỉ dùng chữ ASCII, số và các dấu - _ / .".into());
    }

    let description = prompt("Mô tả thay đổi: ")?;

    if description.is_empty() {
        return Err("Mô tả không được để trống.".into());
    }

    let message = if scope.is_empty() {
        format!("{kind}: {description}")
    } else {
        format!("{kind}({scope}): {description}")
    };

    println!("\nCommit: {message}");
    println!("Push tới: origin/{branch}");

    if !prompt("Tiếp tục? [y/N]: ")?.eq_ignore_ascii_case("y") {
        println!("Đã hủy.");
        return Ok(());
    }

    run("git", &["commit", "-m", &message])?;

    // Chỉ push nhánh hiện tại, không tự đẩy tag.
    let destination = format!("HEAD:refs/heads/{branch}");

    if let Err(error) = run(
        "git",
        &[
            "push",
            "--no-follow-tags",
            "--set-upstream",
            "origin",
            &destination,
        ],
    ) {
        eprintln!(
            "Commit đã được tạo ở máy bạn, nhưng push thất bại. \
             Sửa lỗi kết nối/quyền hoặc đồng bộ nhánh rồi push lại; \
             không cần tạo lại commit."
        );

        return Err(error);
    }

    println!("Đã commit và push.");
    Ok(())
}

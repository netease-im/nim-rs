# 网易云信 IM SDK for Rust

[English](https://github.com/netease-im/nim-rs/blob/main/nim/README.md) · 简体中文

使用 [`nim`](https://crates.io/crates/nim) 为 Rust 应用接入即时通讯和聊天室。

## 快速开始

```sh
cargo add nim
```

将示例保存为 `src/main.rs`，把“您的 App Key”替换为云信控制台中对应应用的 App Key。运行 `cargo run` 即可查看登录状态，无需登录账号。

```rust
use nim::{Client, InitOption};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let data_dir = std::env::current_dir()?.join("nim-data");
    std::fs::create_dir_all(&data_dir)?;
    Client::init(InitOption {
        app_key: "您的 App Key".into(),
        app_data_path: data_dir.to_string_lossy().into_owned(),
        ..Default::default()
    })?;
    let status = Client::login_service().and_then(|service| service.get_login_status());
    Client::uninit()?;
    println!("{:?}", status?);
    Ok(())
}
```

## 发送文本消息

[登录成功](https://github.com/netease-im/nim-rs/blob/main/nim/examples/login.rs)后，在调用 `Client::uninit()` 前，将会话 ID 传给以下函数。

```rust
use nim::{Client, Message, Result, SendMessageResult};

async fn send_text(conversation_id: &str) -> Result<SendMessageResult> {
    let message = Message::text("hello")?;
    Client::message_service()?
        .send_message(&message, conversation_id, &Default::default(), None)
        .await
}
```

[API 文档](https://docs.rs/nim) · [MIT 许可](https://github.com/netease-im/nim-rs/blob/main/nim/LICENSE)

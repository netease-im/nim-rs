# NetEase Yunxin IM SDK for Rust

English · [简体中文](https://github.com/netease-im/nim-rs/blob/main/nim/README.zh-CN.md)

Use [`nim`](https://crates.io/crates/nim) to add messaging and chatrooms to your Rust app.

## Quick start

```sh
cargo add nim
```

Save this example as `src/main.rs`. Replace `YOUR_APP_KEY` with the App Key from the Yunxin console, then run `cargo run` to check the login status without signing in.

```rust
use nim::{Client, InitOption};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let data_dir = std::env::current_dir()?.join("nim-data");
    std::fs::create_dir_all(&data_dir)?;
    Client::init(InitOption {
        app_key: "YOUR_APP_KEY".into(),
        app_data_path: data_dir.to_string_lossy().into_owned(),
        ..Default::default()
    })?;
    let status = Client::login_service().and_then(|service| service.get_login_status());
    Client::uninit()?;
    println!("{:?}", status?);
    Ok(())
}
```

## Send a text message

After [signing in](https://github.com/netease-im/nim-rs/blob/main/nim/examples/login.rs), call this function with the conversation ID before calling `Client::uninit()`.

```rust
use nim::{Client, Message, Result, SendMessageResult};

async fn send_text(conversation_id: &str) -> Result<SendMessageResult> {
    let message = Message::text("hello")?;
    Client::message_service()?
        .send_message(&message, conversation_id, &Default::default(), None)
        .await
}
```

[API reference](https://docs.rs/nim) · [MIT license](https://github.com/netease-im/nim-rs/blob/main/nim/LICENSE)

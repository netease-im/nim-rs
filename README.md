# NetEase Yunxin IM SDK for Rust

English · [简体中文](README.zh-CN.md)

Use `nim` to add instant messaging and chatrooms to Rust apps. It supports async login, messaging, conversations, and event streams without requiring a specific async runtime.

## Quick start

Add this repository as a dependency in your app, then save the example as `src/main.rs`.

```sh
cargo add nim --git https://github.com/netease-im/nim-rs.git
```

Replace `YOUR_APP_KEY` with your Yunxin app’s App Key. Run `cargo run` to check the login status without signing in or setting environment variables.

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

To observe login status changes and message subscriptions, run the [events example](nim/examples/events.rs) from the repository root.

```sh
cargo run --locked -p nim --example events
```

## Log in

To try the [login example](nim/examples/login.rs), set `NIM_APP_KEY`, `NIM_ACCOUNT`, and `NIM_TOKEN` for a test account in the same shell.

```sh
cargo run --locked -p nim --example login
```

[Integration guide (中文)](nim/README.md) · [Native SDK options (中文)](nim-sys/README.md) · [MIT license](LICENSE)

# 网易云信 IM SDK for Rust

[English](README.md) · 简体中文

通过 `nim` 为 Rust 应用接入即时通讯和聊天室。支持异步登录、消息收发、会话管理和事件订阅，无需绑定特定异步运行时。

## 快速开始

在应用目录中添加源码依赖，然后将示例保存为 `src/main.rs`。

```sh
cargo add nim --git https://github.com/netease-im/nim-rs.git
```

请将“您的 App Key”替换为云信控制台中对应应用的 App Key。运行 `cargo run` 查看登录状态，无需登录或设置环境变量。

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

在仓库根目录运行[事件示例](nim/examples/events.rs)，体验登录状态监听和消息订阅。

```sh
cargo run --locked -p nim --example events
```

## 登录

在同一终端设置测试账号的 `NIM_APP_KEY`、`NIM_ACCOUNT` 和 `NIM_TOKEN`，即可运行[登录示例](nim/examples/login.rs)。

```sh
cargo run --locked -p nim --example login
```

[应用接入](nim/README.md) · [原生 SDK 配置](nim-sys/README.md) · [MIT 许可](LICENSE)

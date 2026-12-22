# 网易云信 IM SDK for Rust

使用 `nim` 接入即时通讯和聊天室。支持异步登录、消息收发、会话、群组、好友、文件存储和事件订阅。应用只需添加 `nim`，Cargo 会自动引入匹配版本的 [nim_sys](https://crates.io/crates/nim_sys)。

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

实际应用应在启动时初始化一次，在退出前调用 `Client::uninit()`。需要接收事件时，在登录前调用 `subscribe()` 并持续消费返回的流。丢弃流会结束本地订阅。使用 `watch_status()` 可先获取当前登录状态，再观察后续变化。详见 [API 文档和登录示例](https://docs.rs/nim)。

## 创建和发送消息

初始化对应客户端后，可用 `Message` 或 `ChatroomMessage` 的关联函数创建消息。创建时即可获得 `message_client_id` 和 `create_time`。IM 登录成功后可按以下方式发送文本消息。

```rust
use nim::{Client, Message, Result, SendMessageResult};

async fn send_text(conversation_id: &str) -> Result<SendMessageResult> {
    let message = Message::text("hello")?;
    Client::message_service()?
        .send_message(&message, conversation_id, &Default::default(), None)
        .await
}
```

图片、音频、视频和文件消息在创建时同步读取本地文件。转发已有消息请使用 `Message::forward(&message)` 或 `ChatroomMessage::forward(&message)`，文件类消息需已有上传地址。

## 构建环境

构建脚本按目标平台和架构从云信官网下载同版本的预编译 SDK，无需编译 C++ Bridge。构建机需要 Rust、目标平台链接器和系统证书。Linux 构建机还需 C 预处理器、`pkg-config` 和 OpenSSL 开发包，使用本地 SDK 时也需要这些构建依赖。

正式版仅下载同版本的正式 SDK。预发布版会选择同版本中构建编号不低于预发布编号的最新包。若无匹配包，可通过 `NIM_SDK_DOWNLOAD_URL` 指定配套压缩包，或通过 `NIM_SDK_DIR` 指定解压目录。

| 目标平台 | 支持的架构 | 应用部署 |
| --- | --- | --- |
| Windows MSVC | x86、x64，正式包支持 MT 和 MD，预发布包仅提供 MT（`-C target-feature=+crt-static`） | 将 `bin/` 下的 DLL 放在应用程序旁。导入库 `lib/nim_bridge.lib` 仅用于链接 |
| macOS | Intel、Apple Silicon | 将 dylib 放入应用的 `Contents/Frameworks`，配置 `@executable_path/../Frameworks` 为运行时搜索路径并签名 |
| Linux GNU | x64、arm64 | 将 so 放入应用库目录，配置相对可执行文件的 RUNPATH |
| HarmonyOS | arm64 | 将 so 随对应架构的应用原生库一起打包 |

## 原生库分发

独立运行时请携带同一 SDK 包中的六个动态库，库名为 `nim_bridge`、`nim`、`nim_chatroom`、`h_available`、`nim_quic` 和 `nim_tools_http`。例如 macOS 的 Bridge 为 `libnim_bridge.dylib`。Cargo 运行示例时提供的动态库搜索路径不会自动写入发行包。

需要固定打包来源时，把完整 SDK 解压到本地，设置 `NIM_SDK_DIR` 指向包含 `lib/` 或 `bin/` 的根目录，从同一目录取出上述运行库。也可用 `NIM_SDK_DOWNLOAD_URL` 指定 SDK 压缩包的 HTTPS 地址或本地绝对路径。更多选项见 [nim_sys 构建说明](https://crates.io/crates/nim_sys)。

## 许可证

本 crate 的 Rust 封装采用 MIT 许可证，全文见包内的 `LICENSE`。单独下载的原生 SDK 及其依赖适用各自的许可条款。

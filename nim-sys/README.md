# nim_sys

网易云信 IM SDK 的 Rust FFI 声明，动态链接 `nim_bridge`。开发即时通讯和聊天室应用请使用 [nim](https://crates.io/crates/nim)，由它管理原生调用、内存和事件订阅。

## 选择原生 SDK

Cargo 构建脚本在构建机运行，按目标平台、架构和 Windows CRT 选择 SDK。首次构建会下载预编译包。支持 Windows MSVC x86/x64、macOS x64/arm64、Linux GNU x64/arm64 和 HarmonyOS arm64。Linux 构建机需要 C 预处理器、`pkg-config` 和 OpenSSL 开发包。

按下列优先级选择唯一来源，所选来源有误时构建会报错。

1. `NIM_SDK_DIR` 指向完整 SDK 的解压根目录。
2. `NIM_SDK_DOWNLOAD_URL` 指向 SDK 的 HTTPS 下载地址或本地 `.tar.gz` 绝对路径。可用 `NIM_SDK_SHA256` 指定压缩包的 SHA-256 摘要。
3. 默认通过云信官网查询与 `nim_sys` 版本匹配的 SDK。正式版只匹配同版本的正式 SDK。预发布版从同版本的正式包和预发布包中选择构建编号不低于预发布编号的最新包。

Windows 的预发布包仅提供 MT。使用这类包时，请为 MSVC 目标设置 `rustflags = ["-C", "target-feature=+crt-static"]`。MD 构建需要匹配的正式包，不会自动切换到 MT。

离线构建时先缓存 Cargo 依赖，设置 `NIM_SDK_OFFLINE=1` 并指定本地 SDK，再运行 `cargo build --offline`。

## 链接和运行

动态库必须来自同一构建，包含 `nim_bridge`、`nim`、`nim_chatroom`、`h_available`、`nim_quic` 和 `nim_tools_http`。Windows 使用 `bin/*.dll` 和链接时所需的 `lib/nim_bridge.lib`。macOS 使用 `lib/lib*.dylib`，Linux 和 HarmonyOS 使用 `lib/lib*.so`。

直接依赖 `nim_sys` 的包可在自己的 `build.rs` 中读取 `DEP_NIM_BRIDGE_RUNTIME_DIR` 获取运行库暂存目录。仅依赖 `nim` 的应用请参阅 [应用部署说明](https://crates.io/crates/nim)。

## 调用约定

请按同版本原生 SDK 的 `include/bridge/` 头文件和 [Rust 声明](https://docs.rs/nim_sys) 调用。字符串以 UTF-8 字节数表示长度。调用方须保证指针、长度、回调和上下文的有效期，及时复制借用数据，并按各接口约定释放句柄。禁止让 Rust panic 跨越 C ABI 边界。

## 许可证

本 crate 的 Rust 绑定及构建代码采用 MIT 许可证，全文见包内的 `LICENSE`。单独下载的原生 SDK 及其依赖适用各自的许可条款。

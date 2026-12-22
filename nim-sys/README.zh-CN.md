# nim_sys

[English](https://github.com/netease-im/nim-rs/blob/main/nim-sys/README.md) · 简体中文

[`nim_sys`](https://crates.io/crates/nim_sys) 提供网易云信 IM SDK 的 Rust 底层绑定。接入即时通讯和聊天室时，推荐使用 [`nim`](https://crates.io/crates/nim)，由它管理回调和内存。

## 直接调用 C 接口

```sh
cargo add nim_sys
```

请在 SDK 使用期间保持指针和回调数据有效。如果需要保留回调中的借用数据，请在回调返回前复制。

[API 文档](https://docs.rs/nim_sys) · [MIT 许可](https://github.com/netease-im/nim-rs/blob/main/nim-sys/LICENSE)

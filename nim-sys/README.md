# nim_sys

English · [简体中文](https://github.com/netease-im/nim-rs/blob/main/nim-sys/README.zh-CN.md)

[`nim_sys`](https://crates.io/crates/nim_sys) exposes the C API of the NetEase Yunxin IM SDK to Rust. For messaging and chatrooms, use [`nim`](https://crates.io/crates/nim) to manage callbacks and memory for you.

## Direct access to the C API

```sh
cargo add nim_sys
```

When calling the C API directly, keep pointers and callback data valid for as long as the SDK uses them. Copy borrowed data before returning from a callback.

[API reference](https://docs.rs/nim_sys) · [MIT license](https://github.com/netease-im/nim-rs/blob/main/nim-sys/LICENSE)

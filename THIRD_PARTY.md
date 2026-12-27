# 第三方组件

## Abyssal Garden

[上游作品](https://github.com/Noniv/abyssal-garden) © 2026 Maksymilian Dendura（Noniv），采用 [MIT 许可](samples/abyssal-garden/LICENSE)。[样例目录](samples/abyssal-garden) 记录了来源版本及改动。该许可仅适用于对应作品，不代表上游作者为 Paperware 背书。

## PaperBack

[上游源码](https://github.com/timwaters/paperback/tree/0b92198861f39493bcbe8948750faf644c9cb46f) 通过 Git 子模块固定在 upstream。版权归原作者所有，原始声明保留在各源文件中。

- PaperBack © 2007 Oleh Yuschuk。[Printer.cpp](https://github.com/timwaters/paperback/blob/0b92198861f39493bcbe8948750faf644c9cb46f/Printer.cpp) 标注 GPL v3 或更新版本，[paperbak.h](https://github.com/timwaters/paperback/blob/0b92198861f39493bcbe8948750faf644c9cb46f/paperbak.h) 标注 GPL v2 或更新版本。上游提供 [GPL v3 全文](https://github.com/timwaters/paperback/blob/0b92198861f39493bcbe8948750faf644c9cb46f/LICENSE)。
- [Ecc.cpp](https://github.com/timwaters/paperback/blob/0b92198861f39493bcbe8948750faf644c9cb46f/Ecc.cpp) 基于 Phil Karn（KA9Q）2002 年的 Reed–Solomon 实现，文件头注明 GPL。
- 构建时引用 BZLIB/bzlib.h 中的类型。未链接旧版 bzip2 压缩器或 AES 实现。原版界面、打印机和 TWAIN 接口不参与构建。
- Paperware 的适配位于 build.rs、bridge.cpp 和 page_guard.h。生成的 C++ 片段只保存在 Cargo 构建目录。分发时需保留相关源码、适配文件、构建说明和适用的许可声明。

## 其他依赖

Rust 依赖的版本和来源见 [Cargo.lock](Cargo.lock)。可在仓库根目录执行以下命令列出当前构建目标各依赖声明的许可证。

```powershell
cargo tree --locked --prefix none --format "{p} {l}" | Sort-Object -Unique
```

Microsoft YaHei 从 Windows 系统字体目录读取，不随源码提供字体文件。PyMuPDF 只用于可选回归测试，不链接进 Paperware。

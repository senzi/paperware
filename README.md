# Paperware

把一个能离线运行的 HTML 文件印在纸上。收件人扫描数据页和解密卡，就能在本地恢复原文件。图片、脚本、字体等资源需要事先嵌进 HTML。

**Windows x64 · Rust 命令行原型 · 每份作品 1–2 张 A4 数据页，另附半张 A4 解密卡**

![星海漫游轻量版公开样卡，左侧为密钥，右侧为恢复算法](assets/demo-card.png)

## 先试印一张数据页

有 300 dpi 扫描仪时，建议从[《星海漫游·轻量版》](samples/star-voyage)开始。示例的密钥和原件均已公开，仅供测试。

1. 下载 [75 档数据页](samples/star-voyage/75/data.pdf) 和 [配套双码卡](samples/star-voyage/75/key-card-dual.pdf)。A4 单面打印，选择实际大小 100%，关闭适应页面和省墨。用直尺检查页脚的 50 mm 标尺。
2. 分别扫描数据页和卡片，保存为 `page.png` 和 `card.png`。建议使用灰度、无锐化、无自动二值化。也支持 BMP。卡片可整张 A4 扫描。
3. 按下文[从源码构建](#从源码构建)生成工具，将两张图放入仓库根目录，在 PowerShell 运行以下命令。输出路径须尚不存在。

```powershell
.\target\release\paperware.exe recover .\restored.html .\card.png .\page.png
Get-FileHash .\restored.html, '.\samples\star-voyage\星海漫游·轻量版.html'
```

两个 SHA-256 应相同。程序不会自动预览或执行 HTML。纸卡左侧是密钥，右侧是[可公开的英文算法说明](assets/recovery-qr.txt)。**只分享说明时请单独发送右码或文本，整张卡包含明文密钥。**

## 社区作品 · Abyssal Garden

感谢 [Maksymilian Dendura（Noniv）](https://github.com/Noniv) 创作并开放 [Abyssal Garden](https://github.com/Noniv/abyssal-garden)。这是一片由代码生成的海底世界。恢复后，用支持 WebGPU 的桌面浏览器打开 HTML，等待加载完成，点击 **Dive in**。

[样例与四档 PDF](samples/abyssal-garden) · [100 档数据页](samples/abyssal-garden/100/data.pdf) · [对应解密卡](samples/abyssal-garden/100/key-card.pdf) · [MIT 许可](samples/abyssal-garden/LICENSE)

附署名和许可的样例经 Brotli 压缩并封装后为 39,412 B。300 dpi 扫描可选 75 档两页或 100 档一页。四套样张均已做数字回读。[100 档实扫](samples/abyssal-garden/README.md#100-档实扫记录)使用 300 dpi 实体数据页扫描图和密钥卡 PDF 渲染图，540 个块全部读出，恢复的 100,746 字节与样例完全一致。

## 从源码构建

需要 Git、Rust stable（MSVC x64，支持 Edition 2024）、Visual Studio 2022 C++ 桌面工具和 Windows SDK。制作 PDF 时还会读取系统字体 Microsoft YaHei（`msyh.ttc`）。已在 Rust 1.97.1 与 MSVC 14.42 测试。

```powershell
git clone --recurse-submodules https://github.com/senzi/paperware.git
Set-Location paperware
cargo build --release --locked
```

已有仓库可先运行 `git submodule update --init`。GitHub 源码 ZIP 不带子模块。首次拉取依赖需要联网，缓存齐全后可加 `--offline`。制作和恢复均可断网。

## 制作自己的发行物

```powershell
$pw = '.\target\release\paperware.exe'
& $pw issue '.\samples\star-voyage\星海漫游·轻量版.html' '.\my-edition' 75
```

标题取自文件名。`issue` 创建新目录，仅输出 `data.pdf` 和 `key-card.pdf`。每次制作都会生成新的编号和密钥。**重印请使用原 PDF**，不要混用不同发行物的卡片和数据页。私人发行物建议保存在仓库外。

两页可以逆序扫描。工具直接读取 PNG 或 BMP，请勿将 PDF 路径当作扫描图传入。

```powershell
& $pw recover '.\copy.html' '.\card.bmp' '.\page-2.bmp' '.\page-1.bmp'
```

密钥码损坏时，可用卡面文字组成无 BOM 的 UTF-8 `.card` 文件替代卡图，格式为 `PWR1/<32位小写十六进制发行ID>/<六组密钥>`。保留所有 30 个密钥字符。卡片和密钥都丢失时无法从数据页补回密钥。

## 选择密度

档位表示每英寸数据点数。打印按 600 dpi 栅格排版，扫描分辨率另计。容量是整个 PWR1 封装的字节上限，包含文件名、摘要和认证信息。

| 档位 | 建议扫描 | 单页上限 | 两页上限 | 星海漫游 | Abyssal Garden |
|---|---:|---:|---:|---|---|
| 75 | 300 dpi | 21,600 B | 43,200 B | [轻量版一页](samples/star-voyage/75) · 实扫数据页和卡 | [两页](samples/abyssal-garden/75) |
| 100 | 300 dpi | 39,600 B | 79,200 B | [轻量版一页](samples/star-voyage/100) | [一页](samples/abyssal-garden/100) · 实扫数据页 |
| 150 | 600 dpi | 96,736 B | 193,488 B | [完整版两页](samples/star-voyage/150) | [一页](samples/abyssal-garden/150) |
| 200 | 600 dpi | 175,488 B | 350,992 B | [完整版一页](samples/star-voyage/200) · 实扫数据页 | [一页](samples/abyssal-garden/200) |

八套样张都通过了 PDF 数字回读。表中仅标注实扫数据页的两次测试使用了密钥卡 PDF 渲染图。不同作品或档位的密钥不能混用。《星海漫游》75 档的旧单码卡和新双码卡可通用，其余三档保留早期单码卡。新制作的卡片均为双码。

实测中，75 档的 300 dpi 扫描读出 285 个块，无需冗余补块。200 档一次实际约 300 dpi 的扫描未识别页头，换用 eSCL 直连后以 600 dpi 扫描成功，冗余补回 37 个块。结果仅代表这些样本。整张 A4 在 300 dpi 下约为 2480 × 3508 像素，600 dpi 下约为 4961 × 7016 像素。遇到失败先检查实际图像尺寸和打印缩放，再考虑降低发行密度。

## 封装与调试

工具选择原样、gzip、Brotli 中最短的结果，随后使用 AES-128-GCM 认证加密。恢复时先验证认证标签，再限长解压并检查原文长度和 SHA-256。文件内容按字节保留。原始 HTML 上限为 64 MiB，实际还受纸面容量限制。

| 命令 | 功能 |
|---|---|
| `pack INPUT.html NEW_DIR KEY.card` | 生成中间包和独立明文密钥 |
| `unpack INPUT.pwr KEY.card OUTPUT.html` | 跳过纸面层，验证封装 |
| `encode INPUT NEW_DIR [DENSITY]` | 生成调试用点阵 BMP，默认 150 档 |
| `decode OUTPUT.pwr PAGE...` | 从数据页图像重组中间包 |
| `reprint-card INPUT.pwr OLD_CARD DENSITY OUTPUT.pdf` | 使用已验证的旧卡重排双码卡，密度须与发行时相同 |

当前为本地原型。请只处理可信来源的扫描图，原生图像识别代码尚未完成安全审计。认证成功不能证明作者身份。工具不会检查或下载外链资源，建议制作前先断网测试 HTML。

## 回归测试

```powershell
cargo fmt --check
cargo test --release --locked
# 可选，安装 PyMuPDF 后从完整 PDF 页面验证恢复
python -m pip install PyMuPDF
python tests/pdf_roundtrip.py
```

Rust 测试覆盖位图夹具、容量边界、跨页、错卡和篡改等。Python 脚本以目标扫描分辨率渲染两部作品的八套公开样张及一套新生成的双码发行物，再调用 CLI 比较原始字节。

## 实现与上游

- [Rust CLI](src/main.rs) 管理页面几何、图像输入和输出。[封装](src/package.rs) 与 [PDF 排版](src/pdf.rs) 独立实现。
- [构建脚本](build.rs) 从固定版本的 C++ 子模块提取绘图、识别和重组逻辑，通过 [C ABI](bridge.cpp) 调用。[页描述符检查](page_guard.h) 在重组前执行。更新子模块时需同步复核源码行区间和夹具。
- 纸面核心源自 Oleh Yuschuk 的 PaperBack，使用 [timwaters/paperback 固定提交](https://github.com/timwaters/paperback/tree/0b92198861f39493bcbe8948750faf644c9cb46f)。不要求与原版软件互读。版权及许可说明见[第三方说明](THIRD_PARTY.md)。

# Abyssal Garden · 深海漫游

**原作 [Maksymilian Dendura（Noniv）](https://github.com/Noniv) · [项目主页](https://github.com/Noniv/abyssal-garden) · [MIT License](LICENSE)**

感谢作者将海带森林、沉船、鱼群和水下声景装进一份 HTML，并开放作品供大家体验和再分发。喜欢这份作品，欢迎到原项目为作者点星或反馈。

[下载单文件样例](Abyssal%20Garden.html)。在支持 WebGPU 的桌面 Chrome 或 Edge 中打开，等场景加载后点击 **Dive in**。浏览器需要可用的 WebGPU 环境，恢复文件本身不需要 GPU。

## 选择一套打印

| 密度 | 建议扫描 | 数据页 | 双码卡 |
|---|---|---|---|
| 75 | 300 dpi | [两页](75/data.pdf) | [75 档卡片](75/key-card.pdf) |
| 100 | 300 dpi | [一页](100/data.pdf) | [100 档卡片](100/key-card.pdf) |
| 150 | 600 dpi | [一页](150/data.pdf) | [150 档卡片](150/key-card.pdf) |
| 200 | 600 dpi | [一页](200/data.pdf) | [200 档卡片](200/key-card.pdf) |

四套均为公开演示，分别生成密钥，不能混用。按实际尺寸 100% 打印，同档位的卡与数据页配套使用。[构建与恢复步骤](../../README.md)。四档均通过数字栅格化回读。

### 100 档实扫记录

一张 A4 数据页以 300 dpi 扫描为 2550 × 3508 的 BMP，配合同档密钥卡 PDF 的渲染图恢复。540 个块全部读出，未使用冗余补块。恢复的 100,746 字节与本目录 HTML 逐字节一致。此结果只代表本次设备与样本。

## 来源及改动

- 来源为上游 [index.html](https://github.com/Noniv/abyssal-garden/blob/a596354eff400d458bc2aeb9bdf5e0a9734b2bcf/index.html)，固定提交 `a596354eff400d458bc2aeb9bdf5e0a9734b2bcf`。上游原文件 99,514 字节，SHA-256 为 `ac151ea4a84092e529b98ac21feedc7905c170a7959f6bd6d829ef1b85e56767`。
- 样例改名为 `Abyssal Garden.html`。原文件逐字节保留，在末尾附加一段 HTML 注释，包含作者署名、来源、版本和完整许可。未改动脚本、样式或交互。恢复文件应与本目录的样例比对。
- 含许可的样例为 100,746 字节，SHA-256 为 `c31e1db4b5a31cda48d9ca00c9b0a4ed6898650ae6b1629567c138c78c353806`。Brotli 压缩并封装为 39,412 字节，纸面补齐到 39,424 字节。
- 卡片裁切线下附完整许可。再次分享时请保留署名和许可。样张由 Paperware 项目独立制作，非上游官方发行。

## 重新生成

在仓库根目录构建 release 并安装 PyMuPDF 后执行下列命令。输出目录必须不存在。脚本会添加印刷署名及许可。每次生成都会使用新密钥和发行编号。

```powershell
python samples/abyssal-garden/generate.py target/garden-demo
```

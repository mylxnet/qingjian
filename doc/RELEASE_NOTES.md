# 青简 0.4.2-lite（个人精简版）

基于上游 `qingjian-team/qingjian` v0.4.1 裁剪的 Windows x64 自用精简版。

## 下载哪个

- 附件：`qingjian-0.4.2-lite-windows-x86_64-setup.exe`（约 25.5 MB，64 位 Windows 安装包）。

## 本版改动

- 界面只保留简体中文：删除多国语言资源、界面语言切换入口；保留英文提示、英文候选/补全/音标、候选旁英文译文与 emoji。
- 删除越南语第三输入模式与日/英词汇等级表（`assets/levels`），只保留中文（五笔 86 + 全拼混输）与英文模式；协议版本升到 13。
- 去掉统计功能：删除设置「统计」页与统计采集（`usage-hourly.tsv`）；保留学习排序、置顶、自动造词所需数据。
- 更新检查改为读取本仓库（`mylxnet/qingjian`）的 GitHub Releases，默认开启；版本号统一为 `0.4.2-lite`。
- 保留功能：五笔与全拼混输/分开输入、基础词库、自定义短语、学习与右键置顶、自动造词、英文提示与译文、emoji/颜文字/符号。

## 怎么用

1. 运行安装包，按向导安装到 `D:\Program Files\Qingjian`（覆盖旧版会保留 `%APPDATA%\Qingjian` 的配置与学习数据）。
2. 安装完成后按提示注销或重启 Windows，使新的 TSF 输入法 DLL 生效。
3. 若采用静默安装（不点完成页），安装后请重启电脑或通过开始菜单启动快捷方式启动 `qingjian-server.exe`；旧的 `qingjian_tsf-0.4.1-lite.dll` 重启后会自动删除。

## 前提

- Windows 10/11 x64。
- 本包为自构建、未做代码签名的个人精简版，仅自用；安装包不包含额外运行时依赖。
- 从源码构建需要 Rust 1.100 MSVC 与 Inno Setup 7.1.1，随包数据 `data/generated` 不随仓库分发，需从本机备份安装目录复制（详见 `doc/DEPLOY.md`）。

## 已知说明

- 更新检查读取本仓库 Releases，后续发布新 tag（如 `v0.4.3-lite`）会在设置「关于」与菜单提示更新（不会自动下载）。
- 首次从 0.4.1/0.4.1-lite 升级后，运行中的旧应用仍加载旧 DLL，重启/注销后完成切换。

---

> 本文是 `v0.4.2-lite` 已发布 Release 的归档说明；发新版本时按 [UPGRADE.md](UPGRADE.md) §5 模板重写本文件，再用于 `gh release create --notes-file doc/RELEASE_NOTES.md`。

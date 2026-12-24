# 青简 0.4.3-lite（个人精简版）

基于上游 `qingjian-team/qingjian` v0.4.1 裁剪的 Windows x64 自用精简版。

## 下载哪个

- 附件：`qingjian-0.4.3-lite-windows-x86_64-setup.exe`（约 25.4 MB，64 位 Windows 安装包）。

## 本版改动

### 修复

- 候选右键菜单打开后，**点击菜单外任意位置会自动关闭**，不再需要按键或等候选窗重绘；切换窗口/失去鼠标捕获时也会收起。菜单外点击只关闭菜单，不穿透操作下层窗口。
- 针对本机配置问题补充说明：`renderer = "system"` 是 GDI 退路，无鼠标命中区域（右键/左键/滚轮失效），请使用默认 `renderer = "qingjian"`；不需要五笔字根虚拟键盘时可在设置「输入 → 键位提示」选关闭（`key_hint = "off"`）。

### 调整

- 版本号统一升为 `0.4.3-lite`（三处 app Cargo 版本、Cargo.lock、安装包、文档一致）；协议版本仍为 13。
- 保留功能不变：五笔 86 + 全拼混输/分开输入、基础词库、自定义短语、学习与右键置顶/降权/删除、自动造词、英文提示与译文、英文候选/补全/音标、emoji/颜文字/符号。
- 文档同步更新：`README.md`、`doc/UPGRADE.md`、`doc/DEPLOY.md`、`doc/PROJECT_STATE.md`、`doc/TEST.md` 等。

## 怎么用

1. 运行安装包，按向导安装；覆盖旧版会保留 `%APPDATA%\Qingjian` 的配置与学习数据。
2. 按提示注销或重启 Windows，使新的 TSF 输入法 DLL 生效；旧的 `qingjian_tsf-0.4.2-lite.dll` 在重启后自动清除。
3. 若采用静默安装（不点完成页），安装后请重启电脑或通过开始菜单启动快捷方式启动 `qingjian-server.exe`。
4. 右键候选可用置顶/降权/删除；点菜单外即可收起。若候选窗旁出现五笔字根虚拟键盘，可在设置「输入 → 键位提示」选择「关闭」。

## 前提

- Windows 10/11 x64。
- 本包为自构建、未做代码签名的个人精简版，仅自用；不包含额外运行时依赖。
- 更新检查读取本仓库 GitHub Releases；当前版本与最新 Release 一致时不提示更新，后续发布更高版本 tag 会提示。
- 从源码构建需要 Rust 1.100 MSVC 与 Inno Setup 7.1.1，随包数据 `data/generated` 不随仓库分发，需从本机备份安装目录复制（详见 `doc/DEPLOY.md` / `doc/UPGRADE.md`）。

---

> 发新版本时按 [UPGRADE.md](UPGRADE.md) §5 模板重写本文件，再用于 `gh release create --notes-file doc/RELEASE_NOTES.md`。

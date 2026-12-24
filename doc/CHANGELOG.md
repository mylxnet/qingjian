# 变更记录（Changelog）

## 0.4.3-lite（2026-12-25）

### 修复

- 修复候选右键菜单打开后难以关闭的问题：`apps/windows/server/src/ui/candidates/menu.rs` 打开菜单时 `SetCapture` 捕获鼠标，`WM_LBUTTONDOWN`/`WM_RBUTTONDOWN` 时若光标不在菜单项上则关闭菜单；关闭时释放捕获，并处理 `WM_CAPTURECHANGED`/`WM_CANCELMODE`（切换窗口或弹出系统菜单时也会收起）。菜单外点击只关闭菜单、不穿透到下层窗口（常规右键菜单行为）。
- 记录并修复本机配置问题（不改代码逻辑）：`renderer = "system"`（GDI 退路）无命中区域导致候选右键/左键/滚轮失效，改回 `renderer = "qingjian"`；`key_hint = "auto"` 在青简渲染器下停顿约 700ms 弹出五笔字根虚拟键盘，按需改为 `key_hint = "off"`。

### 调整

- 版本号：三处 app Cargo.toml 与 `Cargo.lock` 统一升为 `0.4.3-lite`；安装包 `qingjian-0.4.3-lite-windows-x86_64-setup.exe`（25.40 MB / 26,635,452 字节）；协议版本仍为 13，保留功能与 0.4.2-lite 一致。
- 文档同步：`README.md`、`doc/UPGRADE.md`、`doc/DEPLOY.md`、`doc/PROJECT_STATE.md`、`doc/PROJECT.md`、`doc/DESIGN.md`、`doc/TEST.md`、`doc/RELEASE_NOTES.md` 更新到 `0.4.3-lite`，并补充 `renderer`/`key_hint` 配置与菜单收起说明。

### 新增 / 优化

- 无功能新增；优化候选右键菜单关闭体验（点菜单外即收起）。

## 0.4.2-lite（2026-12-24）

在 `0.4.1-lite` 基础上继续精简：界面只留简体中文、去掉越南语输入模式与日/英词汇等级表、移除统计功能与统计采集，更新检查改为读取自己的 GitHub Releases，并推送到 `https://github.com/mylxnet/qingjian` 发布。

### 新增

- 更新检查对接 `mylxnet/qingjian` 的 GitHub Releases：`qingjian-update` 直接读 Releases API，按 tag（去掉前缀 `v`）比较版本，非预发布为 `stable`、预发布为 `beta`；资产按文件名识别平台/CPU。
- 发版流程改为在自己的 GitHub 仓库打 `vX.Y.Z-lite` tag 并创建 Release，上传 ASCII 命名的安装包；`DOWNLOAD_URL` 指向 `https://github.com/mylxnet/qingjian/releases`。
- 覆盖升级 `[InstallDelete]` 增加清理旧 `assets\levels` 目录。
- 单元测试：为 GitHub Releases JSON 映射与版本选择新增单元测试。

### 优化

- 界面只保留简体中文：删除 settings/core/platform 三个 crate 的 `de/en/es/ja/vi/zh-Hant` 共 18 个 locale 文件，catalog 只编入 `zh-Hans`；删除设置侧栏「界面语言」入口、菜单与 `[general] ui_language` 配置字段，界面语言固定为 `zh-Hans`。
- 学习语言选择只保留「英语」与「不显示译文」，继续保留候选旁英文译文、英文候选/补全/音标与英文提示。
- 删除越南语第三输入模式：删除 `crates/qingjian-core/src/vietnamese/`、`apps/windows/server/src/dispatch/key/vietnamese.rs`、`ThirdInputMethod`/`double_shift_input` 配置、协议 `vietnamese_mode`/`vietnamese` 字段、Server 与 TSF 的越南语状态与图标逻辑；`PROTOCOL_VERSION` 12 → 13；移除仅越南语用的 `vi` 依赖。
- 删除统计功能：删除设置「统计」页、侧栏与搜索入口、图表/样例与 `Stats` 数据；删除 `qingjian-core` 的 `engine/statistics`（`Usage`/`UsageMeter`/`UsageStats` 采集与打字计时）和 `qingjian-learning` 的 `usage_stats`（`usage-hourly.tsv` 采集）；保留学习所需的 `user.tsv`/`user-choices.tsv`/`user-ngram.tsv`、`user-vocab.tsv` 与 `input-log.jsonl`。
- 生词本时间线不再显示「连续输入几天」，保留按小时的相遇色带与近 7 天统计。

### 调整

- 版本号：`apps/windows/server|tsf|settings/Cargo.toml` 统一升为 `0.4.2-lite`，`Cargo.lock` 同步；安装包为 `qingjian-0.4.2-lite-windows-x86_64-setup.exe`（约 25.50 MB）。
- 更新配置默认 `[update] check = true`；`-lite` 不再视为本地开发版（仅 `dev` 前缀不检查更新）；用户现有配置已改为 `check = true`。
- 随包资源删除 `assets/levels/levels-en.tsv`、`levels-ja.tsv` 与 README，安装包不再打包 `assets/levels`；升级时清理旧目录。
- 文件组织：统计用的数字格式化工具从 `stats/numbers.rs` 精简为 `numbers.rs`，生词本语言名并入 `vocabulary`。
- 文档（2026-12-25）：重写根 `README.md` 为 0.4.2-lite 个人精简版主页（署名 `by Mr lin`）；新增 `doc/UPGRADE.md` 统一升级手册（自己发版升级 checklist + 可选同步上游 + 回滚/排查 + Release 模板）；全量校对 `doc/DESIGN.md`、`PROJECT.md`、`PROJECT_STATE.md`、`TEST.md`、`DEPLOY.md`、`RELEASE_NOTES.md`；上游 `docs/` 保留参考。纯文档改动不升版本号，安装包与已发布 Release 附件不变。补充记录：`renderer = "system"`（GDI 退路）无候选框鼠标命中区域，右键菜单/左键/滚轮需使用默认 `renderer = "qingjian"`；切回青简渲染器后 `key_hint = "auto"` 会在停顿约 700ms 时显示五笔字根键位提示，不需要时设 `key_hint = "off"`（2026-12-25 已将本机用户配置设为 `renderer = "qingjian"`、`key_hint = "off"`，代码与版本不变）。

### 修复

- 修复删除多语言后设置标题栏测试仍期待多语言文案的问题，改为只校验简体中文。
- 修复删除统计与越南语模式后连带失效的测试（降权/输入统计、第三输入法、TSF 模式状态等）。

### 保留功能（验收口径不变）

五笔 86 + 全拼混输与分开输入、基础词库、自定义短语、学习/右键置顶/自动造词、英文提示与译文、英文候选/补全/音标、emoji/颜文字/符号。

## 0.4.1-lite（2026-12-24）

个人精简版：基于上游 `v0.4.1`（提交 `6b66f9d0`）分支 `lite/0.4.1` 裁剪，目标是让本机 Windows 打字/候选不再卡顿，只保留日常输入必需功能。

### 新增

- 精简版独立安装包：`target\installer\qingjian-0.4.1-lite-windows-x86_64-setup.exe`（约 25.79 MB），沿用原 AppId 与卸载记录，覆盖安装到 `D:\Program Files\Qingjian`。
- `qingjian-update` 将 `-lite` 预发布标识视作开发版，不自动提示更新。
- 安装器覆盖升级清理：`[InstallDelete]` 显式删除旧版遗留的模型、通用/成语词库、越南语词表、笔画码表、旧版 WinUI 设置运行时、ONNX Runtime、剪贴板程序、32 位 DLL；`[Code]` 新增 `DeleteLegacyRuntimeDirs` 清理旧运行时各语言资源目录。

### 优化

- 启动加载项精简：Server 启动只加载基础词库 `dict.qj`、英中/中英释义表、英文词表与音标、emoji、五笔方案；不再加载 `general.qj`（127 万条）、`idioms.qj`、领域词库、76 MB 三元模型。
- 按键延迟显著下降（同机 CLI 逐键计时对比）：例如 `nihao` 最慢 306.84ms → 4.55ms、平均 79.77ms → 2.51ms；`shijie` 平均 26.21ms → 3.23ms；`zhongguo` 平均 14.51ms → 6.25ms。
- 安装目录体积：347.61 MB / 235 文件 → 92.74 MB / 18 文件（含一个被占用、已登记重启删除的旧 `qingjian_tsf-0.4.1.dll` 3.99 MB；重启后约 88.75 MB / 17 文件）。
- Server 进程工作集约 75–78.8 MB；CLI 引擎就绪耗时 143ms → 106ms。

### 调整

- 版本号：`apps/windows/server/Cargo.toml`、`apps/windows/tsf/Cargo.toml`、`apps/settings/Cargo.toml` 统一为 `0.4.1-lite`，`Cargo.lock` 同步。
- 配置文件：删除 `predict`、`model`、`clipboard`、`retired` 配置模块；`UpdateConfig::default().check = false`；`DEFAULT_DOMAINS = []`；快捷键删除翻译选中、预测、翻译面板、剪贴板项。
- 协议：`PROTOCOL_VERSION` 11 → 12，移除 `RequestSelection`、`ClientMessage::Selection` 与预测/剪贴板同步相关字段。
- 设置程序：删除云服务页、实验功能页、剪贴板页、词库下载与「更多词库」入口、云端统计 tab、相关快捷键行；词库页只保留随包领域词库、我的词库（导入/开关/移除）与屏蔽词。
- CLI：删除 `zhiyi`、`eval/p2c`、`eval/generate` 与神经重排/知意/P2C/冷启动模型选项，移除 `dotenvy` 依赖；保留查询、逐键计时、回放与评测。
- 打包：`build.ps1` 不再联网抓模型/词库，只校验本地随包数据；不再构建 32 位 DLL、旧设置程序、剪贴板程序与 ONNX Runtime；`qingjian.iss` 同步精简 `[Files]`、`[Icons]`、`[Run]`、`[UninstallRun]`。

### 删除

- crate：`qingjian-predict`（云联想/AI 翻译/云释义）、`qingjian-voice`（语音）、`qingjian-neural`（本地神经模型）、`qingjian-clipboard`、`qingjian-clipboard-sync`、`qingjian-download`。
- 应用/平台：`apps/clipboard`、`apps/windows/settings`（旧 WinUI 设置）、`apps/macos`、`apps/linux`、`apps/android`（ios/mobile 本就不存在）。
- 工具：`tools/dict-convert`。
- 代码能力：云联想与云端整句、AI 划词/面板翻译、语音识别、本地神经重排与知意选词重排、剪贴板历史与设备同步、词库/模型在线下载、32 位 TSF DLL 注册与打包；`panel` 翻译功能移除（`PanelFrame.translate` 字段保留且固定为 `None`）。
- 随包数据：`zhangju-full.qjm`、`dicts/general.qj`、`dicts/idioms.qj`、`vietnamese*.qj`、`codes/stroke.qj`。
- 用户目录数据：`%LOCALAPPDATA%\Qingjian\downloads\dicts\domain-it-computing.qj`、`domain-places.qj`（本机覆盖安装时已删除）。

### 修复

- 修复裁剪后编译与测试问题：settings 图标映射表长度、docs 链接测试、config_keys 字段测试、learning 中 `accept_prediction` 测试、server 的 Shift+Tab 测试在删除预测后未清空输入法组合的问题。

### 保留功能（验收口径）

- 五笔 86 与全拼混输、纯拼音/纯五笔分开输入；
- 基础词库 `dict.qj`、自定义短语；
- 学习与词频置顶、右键置顶/降权/删除、自动造词与五笔组词；
- 候选旁英文译文（`glossary-en.qj`/`glossary-zh.qj`）、英文候选/补全/音标（`english.qj`/`english-ipa.qj`）、输入时英文提示；
- emoji / 颜文字 / 符号；
- `v` 模式表达式读系统剪贴板（`shortcut/clipboard.rs`，与已删剪贴板历史无关）。

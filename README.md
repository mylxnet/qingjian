<p align="center">
  <img src="assets/icon/qingjian-mark.svg" alt="青简图标" height="108">
</p>

<h1 align="center">青简 0.4.3-lite（个人精简版）</h1>

<p align="center"><strong>五笔 + 全拼混输 · 轻量、离线、自用的 Windows 输入法</strong></p>

<p align="center">
  <a href="https://github.com/mylxnet/qingjian/releases/latest"><img src="https://img.shields.io/github/v/release/mylxnet/qingjian?label=release" alt="release"></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-GPL--3.0--or--later-blue" alt="License: GPL-3.0-or-later"></a>
  <img src="https://img.shields.io/badge/platform-Windows%2010%2F11%20x64-blue" alt="Windows 10/11 x64">
</p>

> 基于 [qingjian-team/qingjian](https://github.com/qingjian-team/qingjian) `v0.4.1`（提交 `6b66f9d0`）裁剪维护的个人自用精简版，作者署名：**by Mr lin**。
> 当前版本：**0.4.3-lite** ｜ 代码仓库：<https://github.com/mylxnet/qingjian> ｜ 下载：[Releases](https://github.com/mylxnet/qingjian/releases)

## 这是什么

这是从上游青简 `v0.4.1` 裁剪出来的 Windows 64 位自用版本：去掉不需要的云端、统计、多语言与非 Windows 平台代码和数据，专注日常中文输入与五笔/拼音混输，打字和候选更轻快，安装包更小（约 25.4 MB）。全部输入、词库、学习与英文译文都在本机完成，无账号、无云端请求（更新检查除外）。

如果你的目标是使用完整上游功能（整句模型、AI 翻译、语音、剪贴板同步、多平台），请使用 [上游仓库](https://github.com/qingjian-team/qingjian)。

## 功能一览

**保留**

- 五笔（86）与全拼混输，也可分别单独使用纯五笔或纯拼音；
- 基础词库、自定义短语（「短语」页）；
- 学习与排序：词频、个人 n-gram/choices 学习，重码按使用频率置顶；
- 候选右键菜单：置顶/取消置顶、降权、删除；
- 自动造词：拼音自动造词与五笔连续组词（`[auto_phrase]`）；
- 英文提示：中文模式下英文候选/补全、英文音标；候选旁英文译文（`glossary-en.qj`）与英文候选旁中文释义（`glossary-zh.qj`）；
- emoji / 颜文字 / 符号；
- 中英模式切换（「语言」页可设置切换键，学习语言可选「英语」或「不显示译文」）；
- `v` 模式表达式读取系统剪贴板（与已删除的剪贴板历史功能无关）；
- 简体中文界面，设置侧栏包含：输入、候选、语言、外观、快捷键、短语、词库、生词本、高级、关于；
- 更新检查：读取本仓库 GitHub Releases，有新版本时在设置「关于」与菜单提示（不自动下载）。

**已移除**

- 云联想/云端整句、AI 划词与面板翻译、语音；
- 本地神经模型/重排与知意选词重排；
- 剪贴板历史与局域网同步、词库/模型下载；
- 设置「统计」页及 `UsageStats`/`usage-hourly.tsv` 采集（保留学习排序必需的数据与 `input-log.jsonl`）；
- 越南语第三输入模式（协议版本 `12 → 13`）；
- 多国界面语言（仅保留 `zh-Hans`）与日/英词汇等级表 `assets/levels`；
- 非 Windows 平台（macOS、Linux、Android 等）及 32 位 TSF DLL。

## 下载与安装

- 下载：[Releases](https://github.com/mylxnet/qingjian/releases) 中的附件 `qingjian-0.4.3-lite-windows-x86_64-setup.exe`（ASCII 文件名，约 25.4 MB）。
- 系统要求：Windows 10/11 x64。
- 本机约定安装目录：`D:\Program Files\Qingjian`（沿用原 AppId 与卸载记录，覆盖安装会保留 `%APPDATA%\Qingjian` 的配置与学习数据）。

**交互安装**：双击安装包，确认安装目录后完成安装，按提示注销或重启 Windows，使新的 TSF 输入法 DLL 生效；随后在系统输入法列表中选择「青简」。

**静默覆盖安装**（PowerShell，目录含空格必须整体加引号）：

```powershell
$setup = 'e:\app\输入法\qingjian\target\installer\qingjian-0.4.3-lite-windows-x86_64-setup.exe'
Start-Process -FilePath $setup `
  -ArgumentList '/VERYSILENT /SUPPRESSMSGBOXES /NORESTART /DIR="D:\Program Files\Qingjian"' -Wait
```

静默安装不会点击完成页的「启动 Server」，也不会自动拉起常驻进程；安装后请重启电脑（由启动快捷方式拉起），或通过资源管理器启动 `D:\Program Files\Qingjian\qingjian-server.exe`。不要从临时终端会话直接启动后当成常驻进程。升级后旧版本的 `qingjian_tsf-*.dll` 若仍被运行中的应用占用，会在注销/重启后自动删除。

## 快速上手

- 在任意输入框中切换到「青简」后即可打字：直接输入拼音（如 `nihao`）或五笔码（如 `ggll`），混输时按候选顺序选择；单字/词候选可用数字键或上下方向键选择（具体按键见设置「输入」「候选」）。
- 候选上右键可置顶/取消置顶/降权/删除；左键点候选、滚轮翻页也可用；菜单打开后点菜单外任意位置或切换窗口会自动收起。这些鼠标操作依赖默认的「青简渲染器」（`[general] renderer = "qingjian"`，设置「输入」页可查看）；`renderer = "system"` 只是渲染器异常时的退路，不支持候选框鼠标操作。
- 如在候选窗旁看到五笔字根/双拼虚拟键盘影响使用，可在设置「输入 → 键位提示」选「关闭」（对应 `[general] key_hint = "off"`）；`auto` 为停顿约 0.7 秒时提示，`always` 为一直显示。
- 常用词会随选择频率自动前置。
- 连续输入常用词组会自动造词；五笔连续单字可自动组词。
- 中文模式下会显示英文候选/补全与音标；候选旁显示英文译词，可在「语言」页把学习语言设为「不显示译文」。
- 设置项位于「青简设置」：可调整输入方案、候选数量、主题外观、快捷键、自定义短语、词库开关、生词本与更新检查。
- 配置文件与数据：`%APPDATA%\Qingjian\config.toml`（配置）、`%APPDATA%\Qingjian\learning\`（学习数据）、`%LOCALAPPDATA%\Qingjian\logs\`（日志）。升级/覆盖安装不会清空这些数据。

## 更新与发版

- 设置「关于」页与菜单会提示新版本；更新检查默认开启（`[update] check = true`），请求本仓库 Releases API：
  `https://api.github.com/repos/mylxnet/qingjian/releases?per_page=20`，按 tag（去掉前缀 `v`）与当前版本比较，只提示、不自动下载。
- 发版规则：语义化 tag `vX.Y.Z-lite`，在 GitHub Releases 上传 ASCII 命名的安装包附件，Release 说明使用 `doc/RELEASE_NOTES.md`；`main` 已开启基础保护（禁止强制推送与删除，仍允许正常直接推送）。
- 完整升级步骤（自己发版升级、可选同步上游新版本、回滚与排查）见 [doc/UPGRADE.md](doc/UPGRADE.md)。

## 从源码构建

**前置环境**

- Windows 10/11 x64 + PowerShell 7；
- Rust 1.100.0 MSVC 工具链（国内 crates 镜像源，如 rsproxy）；
- Inno Setup 7.1.1（`C:\Program Files\Inno Setup 7\ISCC.exe`，可用环境变量 `QINGJIAN_ISCC` 指定）；
- 提交/推送/发布使用 WSL（当前为 `lxsyzd`）中的 `git` 与 `gh`；Windows 侧无 `git` 也可构建（`build.ps1` 会自动跳过 git 短哈希）。

**准备随包数据**（`data/generated/` 不入 git，需本机已有 6 个 `.qj` 文件）：

```powershell
$env:CARGO_NET_GIT_FETCH_WITH_CLI = 'false'
$src = 'E:\app\输入法\backup\Qingjian-0.4.1-installed\data\generated' # 也可从已安装目录复制
$dst = 'e:\app\输入法\qingjian\data\generated'
New-Item -ItemType Directory -Force -Path "$dst\schemes" | Out-Null
Copy-Item -LiteralPath "$src\dict.qj","$src\glossary-en.qj","$src\glossary-zh.qj","$src\english.qj","$src\english-ipa.qj" -Destination $dst -Force
Copy-Item -LiteralPath "$src\schemes\wubi86.qj" -Destination "$dst\schemes\wubi86.qj" -Force
```

**测试与打包**：

```powershell
Set-Location 'e:\app\输入法\qingjian'
$env:CARGO_NET_GIT_FETCH_WITH_CLI = 'false'

# 全量测试（本机 TSF 的 3 个键盘布局测试为既有环境失败，见 doc/TEST.md）
cargo test --workspace -j 4

# 完整构建（校验数据 + release 构建 server/tsf/settings + Inno 打包）
pwsh -File apps\windows\installer\build.ps1

# 仅重打安装包（已构建过 target\release）
pwsh -File apps\windows\installer\build.ps1 -SkipBuild
```

产物：`target\installer\qingjian-0.4.3-lite-windows-x86_64-setup.exe`。若改动过版本号，先用不带 `--locked` 的 `cargo check`/`cargo build` 刷新 `Cargo.lock`，再交给脚本使用 `--locked`。`build.ps1` 与 `qingjian.iss` 是打包素材，必须保留。

## 项目结构

```
qingjian/
├─ apps/
│  ├─ settings/                 # 新版设置程序（10 个页面，仅简体中文）
│  ├─ cli/                      # 诊断/回放/逐键计时 CLI
│  └─ windows/
│     ├─ server/                # 常驻服务端（输入、候选、学习、IPC）
│     ├─ tsf/                   # Windows TSF 输入法 DLL
│     ├─ installer/             # build.ps1 + qingjian.iss（打包素材）
│     └─ scripts/               # 安装/注册辅助脚本
├─ crates/                      # 12 个 workspace crate
│  ├─ qingjian-core/            # 引擎（混输、排序、学习、英文/emoji/译文）
│  ├─ qingjian-platform/        # 配置、协议（PROTOCOL_VERSION=13）、平台适配
│  ├─ qingjian-learning/        # 频率/个人词库/自动造词学习
│  ├─ qingjian-dictionary/      # 词库格式与加载
│  ├─ qingjian-translate/       # 候选英文译文
│  ├─ qingjian-update/          # GitHub Releases 更新检查
│  ├─ qingjian-render/、qingjian-format/、qingjian-code/、qingjian-lm/
│  ├─ bamboo-slip/              # 自绘界面控件
│  └─ bamboo-slip-i18n/         # 界面 i18n（仅编入 zh-Hans）
├─ assets/                      # emoji/icon/sample/stroke 等资源（levels 已删除）
├─ data/generated/              # 随包 .qj 数据（gitignore，不入库）
├─ doc/                         # 个人精简版文档（见下）
├─ docs/                        # 上游原始文档（保留参考，不代表精简版全部功能）
├─ tools/                       # 开发/发布辅助工具（上游工具按需保留）
├─ Cargo.toml / Cargo.lock / rust-toolchain.toml
└─ LICENSE                      # GPL-3.0-or-later
```

## 文档导航

| 文档 | 用途 |
| --- | --- |
| [doc/UPGRADE.md](doc/UPGRADE.md) | **后续升级手册**：自己发版升级 checklist、同步上游步骤、回滚与排查 |
| [doc/DEPLOY.md](doc/DEPLOY.md) | 构建环境、打包、静默安装、启动与验证命令 |
| [doc/PROJECT_STATE.md](doc/PROJECT_STATE.md) | 当前状态、架构决策、踩坑记录、已知限制与待办 |
| [doc/TEST.md](doc/TEST.md) | 测试用例、实际结果、性能/体积对比与已知限制 |
| [doc/CHANGELOG.md](doc/CHANGELOG.md) | 版本变更记录（新增/优化/修复/调整） |
| [doc/DESIGN.md](doc/DESIGN.md) | 裁剪方案、功能保留口径、决策与变更记录 |
| [doc/PROJECT.md](doc/PROJECT.md) | 0.4.1-lite 详细技术方案（历史基线，含 0.4.2/0.4.3 补充） |
| [doc/RELEASE_NOTES.md](doc/RELEASE_NOTES.md) | 当前版本 `v0.4.3-lite` 的 Release 说明（发新版时重写） |

上游原有 `docs/` 目录作为参考保留，未逐篇同步精简版改动；精简版以 `doc/` 下文档及仓库 Releases 为准。

## 许可与致谢

- 代码沿用上游 [GPL-3.0-or-later](LICENSE) 许可；上游项目名称与 logo 不包含在代码授权中。
- 感谢上游 [qingjian-team/qingjian](https://github.com/qingjian-team/qingjian)（`v0.4.1`）及所有贡献者；随包数据各有来源与许可，见 `LICENSE` 与上游原文档。
- 本仓库为个人精简维护版本，非上游官方发布渠道。

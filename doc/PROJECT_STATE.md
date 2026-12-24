# 项目状态 / 交接文档（0.4.3-lite）

## 1. 当前状态

- 版本：`0.4.3-lite`（三处 Cargo.toml 与 Cargo.lock 一致；安装包文件名含 `0.4.3-lite`）
- 基线：上游 `v0.4.1`（`6b66f9d0`），当前分支 `main`（原 `lite/0.4.1` 指向 `e831dd74`），目标仓库 `https://github.com/mylxnet/qingjian`（`main` 已开基础保护：禁强推/禁删除，允许直接推送）
- 日期：2026-12-24（0.4.2-lite 功能发布）；2026-12-25（文档重写、本机配置修复、0.4.3-lite 右键菜单修复）
- 进度：0.4.3-lite 代码/测试/打包/覆盖安装已完成，文档已同步；已提交并推送 `main`（`2f6dba49`）、打 tag `v0.4.3-lite`、创建 GitHub Release <https://github.com/mylxnet/qingjian/releases/tag/v0.4.3-lite>（附件 26,635,452 字节，与本地一致）；待用户重启应用使 0.4.3-lite DLL 生效并验收。0.4.2-lite 已发布：`main` 功能提交 `e831dd74`、文档提交 `c5540170`/`64ad9607`，tag `v0.4.2-lite`，Release <https://github.com/mylxnet/qingjian/releases/tag/v0.4.2-lite>（附件 26743219 字节）。
- 本机安装位置：`D:\Program Files\Qingjian`（已覆盖安装 0.4.3-lite，Server 运行中 PID 12836，工作集 79.93 MB）
- 安装包：`target\installer\qingjian-0.4.3-lite-windows-x86_64-setup.exe`（25.40 MB / 26,635,452 字节，SHA256 `814BF19B34851FCC618480C708E6BE752A7FC84FEC737EEC8094BB77DDFD31F7`）

## 2. 已完成功能与改动

### 2.1 保留功能（验收口径）

- 五笔 86 + 全拼混输、纯拼音/纯五笔分开输入；
- 基础词库 `dict.qj`、自定义短语；
- 学习（词频置顶、个人 n-gram/choices）、右键置顶/降权/删除、自动造词与五笔组词；
- 候选旁英文译文（`glossary-en.qj` / `glossary-zh.qj`）、英文候选/补全/音标（`english.qj` / `english-ipa.qj`）、输入时英文提示；学习语言只可选「英语」或「不显示译文」；
- emoji / 颜文字 / 符号；
- `v` 模式表达式读系统剪贴板（`shortcut/clipboard.rs`，与已删剪贴板历史无关）；
- 界面只保留简体中文：设置/托盘/菜单/提示均为中文，保留英文提示/候选/音标与英文译文；
- 设置侧栏 10 页：输入、候选、语言、外观、快捷键、短语、词库、生词本、高级、关于（无统计页、无界面语言页）；
- 文档体系：根 `README.md`（个人精简版主页）、`doc/UPGRADE.md`（后续升级手册）、`DEPLOY.md`、`PROJECT_STATE.md`、`TEST.md`、`CHANGELOG.md`、`RELEASE_NOTES.md`、`DESIGN.md`、`PROJECT.md`；上游 `docs/` 保留参考。

### 2.2 0.4.2-lite 新增清理

- **多国语言清理**：删除 `apps/settings/locales`、`crates/qingjian-core/locales`、`crates/qingjian-platform/locales` 下的 `de/en/es/ja/vi/zh-Hant` 共 18 个文件，三个 `i18n.rs` 只编入 `zh-Hans`；删除设置侧栏/菜单「界面语言」入口、`Popup::UiLanguage` 与 `[general] ui_language` 配置字段/常量/测试；`Config::load` 固定 `set_locale("zh-Hans")`。
- **越南语输入模式删除**：删除 `crates/qingjian-core/src/vietnamese/`、`apps/windows/server/src/dispatch/key/vietnamese.rs`、`crates/qingjian-platform/src/config/third_input_method.rs`；删除 `ThirdInputMethod`/`double_shift_input`、协议 `vietnamese_mode`/`vietnamese` 字段、Server/TSF 越南语模式状态/图标/双击 Shift 逻辑；`PROTOCOL_VERSION` 12 → 13；根与 core `Cargo.toml` 移除 `vi` 依赖。
- **统计功能删除**：删除设置统计页（`view/pages/stats`、`stats` 模块、侧栏/搜索入口、`Glyph::Stats`、样例与截图）与 core `engine/statistics`（`Usage`/`UsageMeter`/`UsageStats`/`Typing`）、learning `usage_stats`（`usage-hourly.tsv`）；生词本去掉连续输入天数；保留学习所需的词频/选择/ngram/vocab 与 `input-log.jsonl`；数字格式化精简为 `apps/settings/src/numbers.rs`，生词本语言名并入 `vocabulary`。
- **更新检查改读 GitHub Releases**：`RELEASES_URL = https://api.github.com/repos/mylxnet/qingjian/releases?per_page=20`，`DOWNLOAD_URL = https://github.com/mylxnet/qingjian/releases`，可用 `QINGJIAN_UPDATE_INDEX` 覆盖；按 tag 去 `v` 比较版本，draft 跳过、prerelease → beta、其余 stable，资产按文件名识别平台/CPU；`Version::is_dev()` 只认 `dev` 前缀，`-lite` 正常参与比较；`UpdateConfig::default().check = true`；用户配置已设 `check = true`。
- **版本与打包**：三个 app Cargo.toml 升 `0.4.2-lite`；`build.ps1`/`qingjian.iss` 移除 `assets/levels/*.tsv` 并把 `{app}\assets\levels` 加入 `[InstallDelete]`；仓库删除 `assets/levels`。

### 2.3 0.4.1-lite 既有删除（仍生效）

- crate：`qingjian-predict`、`qingjian-voice`、`qingjian-neural`、`qingjian-clipboard`、`qingjian-clipboard-sync`、`qingjian-download`；
- 应用/平台：`apps/clipboard`、`apps/windows/settings`、`apps/macos`、`apps/linux`、`apps/android`；
- 工具：`tools/dict-convert`；
- 代码能力：云联想/云端整句、AI 划词与面板翻译、语音、本地神经重排/知意选词重排、剪贴板历史与同步、词库/模型下载、32 位 TSF DLL；
- 随包数据：`zhangju-full.qjm`、`dicts/general.qj`、`dicts/idioms.qj`、`vietnamese*.qj`、`codes/stroke.qj`、`assets/levels/*`。

### 2.4 本机部署结果（0.4.2-lite，历史记录）

- 覆盖安装：退出码 0，注册表 `DisplayName = 青简 0.4.2-lite`、`DisplayVersion = 0.4.2-lite`。
- 目录：16 文件 **91.06 MB**（含待重启删除的旧 `qingjian_tsf-0.4.1-lite.dll` 3.27 MB）；`assets/levels` 已清理；重启后预计 15 文件约 87.79 MB。
- 启动：通过 `explorer.exe` 启动 Server（PID 9696，父进程 explorer），工作集 79.68 MB；日志确认仅加载 `dict.qj`、`glossary-en/zh`、`english`、`english-ipa`、`emoji`、`wubi86`，无越南语/统计加载；出现一条旧 DLL 协议 12 与新 Server 协议 13 不同告警，重启后消失。
- 用户配置：`%APPDATA%\Qingjian\config.toml` 已设 `[update] check = true`（旧 `double_shift_input` 等未知键被忽略）。
- 备份：`E:\app\输入法\backup\Qingjian-0.4.1-installed`、`config.toml`、`config-before-w9.toml`、`baseline-typing.txt`、`lite-typing.txt`、`workspace-test-042.log`。

### 2.5 0.4.3-lite 修复与本机验证（2026-12-25）

- **右键菜单点外部关闭**：`apps/windows/server/src/ui/candidates/menu.rs` 打开菜单后 `SetCapture(hwnd)`；`WM_LBUTTONDOWN`/`WM_RBUTTONDOWN` 时 `pick()` 若光标不在菜单项上改为 `close()`；`close()` 在持有捕获时 `ReleaseCapture()`；窗口过程新增 `WM_CAPTURECHANGED | WM_CANCELMODE => close()`。菜单外点击只关闭菜单，不穿透下层窗口。
- **本机配置修复**：`renderer` 从 `"system"` 改为 `"qingjian"`（恢复右键菜单/左键/滚轮，主题 `slate` 生效）；`key_hint` 从 `"auto"` 改为 `"off"`（不再弹五笔字根虚拟键盘）。备份：`config-before-renderer-fix.toml`、`config-before-keyhint-off.toml`。
- **测试**：`cargo check --workspace --tests` exit 0；`cargo test --workspace -j 4` → **1718 passed，3 failed，2 ignored**（仅 3 个既有 TSF 键盘布局环境失败，与 0.4.2-lite 相同）；日志 `E:\app\输入法\backup\workspace-test-043.log`。
- **构建**：`pwsh -File apps\windows\installer\build.ps1` exit 0 → `qingjian-0.4.3-lite-windows-x86_64-setup.exe`（26,635,452 字节 / 25.40 MB）。
- **覆盖安装**：先停旧 Server 再静默安装（`/DIR="D:\Program Files\Qingjian"`）exit 0；卸载记录 `DisplayName = 青简 0.4.3-lite`、`DisplayVersion = 0.4.3-lite`、`InstallLocation = D:\Program Files\Qingjian\`。
- **安装目录**：16 文件 91.05 MB（含待重启删除旧 `qingjian_tsf-0.4.2-lite.dll` 3.24 MB；重启后 15 文件约 87.81 MB）。
- **Server**：经 `explorer.exe` 启动，PID 12836，工作集 79.93 MB；启动日志确认加载资源正常、`候选窗口与状态条使用青简渲染器 elapsed=16.202ms`；配置保留 `renderer="qingjian"`、`key_hint="off"`；协议版本仍 13。
- **待办**：用户重启/注销使 0.4.3-lite DLL 生效并实测右键菜单点外部关闭；确认后提交推送并发布 `v0.4.3-lite`。

## 3. 踩过的坑（现象 / 根因 / 修复 / 教训）

### 3.1 静默安装带空格目录装错位置

- 现象：静默安装后 `D:\Program Files\Qingjian` 未更新，实际新装在 `D:\Program`。
- 根因：`-ArgumentList` 传参未给 `/DIR` 加引号，Inno 截断到第一个空格。
- 修复：卸载误装副本后以整串 `'/VERYSILENT /SUPPRESSMSGBOXES /NORESTART /DIR="D:\Program Files\Qingjian"'` 重装。
- 教训：带空格参数的静默安装必须保留引号；装完核对 `InstallLocation` 与实际目录。

### 3.2 Inno Pascal 注释中的 `{app}`

- 现象：`iscc` 报 `Syntax error`。
- 根因：Inno `[Code]` 段里 `{` `}` 是 Pascal 注释定界符，注释中写 `（{app} 下…）` 被当成注释结束。
- 修复：注释改为「安装目录下…」，不出现花括号。
- 教训：Iss 脚本的 Pascal 注释内不要写 `{xxx}` 占位符。

### 3.3 删除预测后服务端 Shift+Tab 测试残留拼音

- 现象：`shift_tab_pages_back_and_tab_pages_forward` 失败，英文模式候选为空。
- 根因：测试依赖已删除的预测整句来清空 `qq`；改写后残留组句 `qqhel`。
- 修复：切英文模式前发送 Esc 清空组合；测试通过。

### 3.4 learning 测试引用已删接口

- 现象：`no method named accept_prediction found`。
- 根因：`phrase_tests/boundaries.rs` 针对已删云端整句。
- 修复：删除该云整句测试，保留本地组词边界测试。

### 3.5 settings 裁剪引发的连带编译/测试错误

- 现象：`rows.rs` 数组长度不匹配、`docs.rs` 链接测试失败、测试引用已删字段/剪贴板/旧模型。
- 根因：静态映射表长度/测试断言仍按旧功能清单。
- 修复：同步调整 `ROWS`、删除失效链接与测试；0.4.2-lite 再减 `double_shift_input` 行至 79。

### 3.6 更新检查误报风险（0.4.2-lite 已解决）

- 现象（0.4.1-lite 预防）：`0.4.1-lite` 在 semver 中低于官方 `0.4.1`，开启检查会误提示新版。
- 旧处理：`is_dev()` 把 `lite` 当开发版、默认关闭检查。
- 0.4.2-lite 修复：更新源改为 `mylxnet/qingjian` Releases；`is_dev()` 只认 `dev` 前缀，`-lite` 正常参与版本比较（`0.4.1-lite < 0.4.2-lite`），默认 `check = true`。
- 教训：自维护分支应读自己的 Release 源，版本比较规则需与新版本命名一致。

### 3.7 workspace 构建瞬时错误

- 现象：`cargo test --workspace` 出现 `found staticlib displaydoc`、`invalid metadata files for crate toml` 等不一致错误。
- 处理：确认无残留 cargo 进程后以 `-j 4` 重跑恢复；未改动依赖。
- 教训：Windows 下 cargo 被中断/并发时，先清残留进程、降低并行度再重试。

### 3.8 Windows 环境无 git 命令

- 现象：PowerShell 中无 `git`，但仓库有 `.git`。
- 解决：通过 WSL `lxsyzd` 执行 git/gh：`wsl -d lxsyzd -- bash -lc "cd /mnt/e/app/输入法/qingjian && git ..."`；`gh` 已登录 `mylxnet`。
- 教训：提交/推送/发布统一走 WSL；`build.ps1` 有 `Get-Command git` 保护。

### 3.9 覆盖安装后输入法打不开（Server 未运行）

- 现象：覆盖安装后用户反馈打不开；`qingjian-server.exe` 无进程，最新日志停在验收启动。
- 根因：静默安装不走完成页 `NextButtonClick`，不自动启动 Server；命令会话启动的子进程随作业回收；`{commonstartup}\青简 Server.lnk` 要下次登录才由 Explorer 拉起。
- 修复：通过 `explorer.exe` 启动 `D:\Program Files\Qingjian\qingjian-server.exe`（父进程 Explorer），日志确认服务恢复。
- 教训：验收必须模拟真实登录自启（Explorer 启动快捷方式或重启电脑），不要把命令会话子进程当常驻；`DEPLOY.md` 已写入。

### 3.10 删除多语言后标题栏测试失败

- 现象：0.4.2-lite 第一次 `cargo test --workspace` 中 `qingjian-settings` 的 `titlebar_settings_label_matches_prototype_for_all_locales` 失败：`missing localized titlebar label: 設定`。
- 根因：只保留 `zh-Hans` 后 `CATALOG.variants("common.settings")` 只含「设置」，测试仍要求 6 种语言译文。
- 修复：测试改为 `titlebar_settings_label_is_simplified_chinese_only`，断言 `variants == ["设置"]`；settings 41 项通过。
- 教训：裁剪 locale 时要同步检查 `variants(...)` 类多语言断言测试。

### 3.11 删除统计/越南语模式的测试连带

- 现象：删除 `engine/statistics`、`usage_stats`、越南语后端后，部分测试引用 `UsageMeter/UsageStats/USAGE_FILE`、`MemoryMeter`、`vietnamese_mode` 等旧接口。
- 修复：删除依赖已删功能的断言与用例（如英文 usage 测试、`composing.rs` 的 usage 文件断言、server modes 的越南语用例），保留学习与输入主链路测试；最终 1718 passed（对比 0.4.1-lite 1746 passed）。
- 教训：移除模块后优先按编译错误逐个核对测试，确认删的是旧功能断言而不是误删主链路覆盖。

### 3.12 推送 GitHub 的 token 权限

- 现象：`git push` 先用原细粒度 token 报 `403 Resource not accessible by personal access token`（缺 Contents 写权限）；换经典 PAT 后能写仓库，但仍被拒 `refusing to allow a Personal Access Token to create or update workflow '.github/workflows/audit.yml' without 'workflow' scope`。
- 根因：新仓库为空，首次推送 main 会写入历史中的 `.github/workflows`，经典 PAT 需同时具备 `repo` 与 `workflow`；旧 `gh` 2.4 的 `gh auth git-credential` 也不可用，推送时需 `GIT_ASKPASS` 读取 `hosts.yml` 的 token（临时脚本用完即删）。
- 修复：用户在 GitHub 给经典 PAT 勾选 `workflow` 后重推成功（main `e831dd74` + tag `v0.4.2-lite`）；`gh release create` 上传附件成功。
- 教训：自建仓库首次推送前确认 PAT 同时有 `repo` 与 `workflow`；token 值不要写进脚本或命令历史。

### 3.13 候选框右键无反应（system 渲染器整窗穿透）

- 现象：用户反馈在候选框界面点右键没有效果。检查用户配置发现 `[general] renderer = "system"`；该模式下左键点选候选、滚轮翻页、翻页箭头同样失效。
- 根因：`renderer = "system"` 走 GDI 画法（`apps/windows/server/src/ui/candidates/mod.rs` 的 `show_gdi`），进入 GDI 分支前执行 `click::set_hits(Vec::new(), (0, 0))` 清空命中区域；`click.rs` 的 `WM_NCHITTEST` 在命中区域为空时全部返回 `HTTRANSPARENT`，鼠标消息直接穿透到下层应用。右键菜单处理代码（`WM_RBUTTONUP → handle_candidate_menu`）虽然存在，但窗口收不到鼠标事件，日志也没有「候选右键菜单」记录。上游 `v0.4.1` 也是同样设计，属配置落入退路路径，不是 0.4.2-lite 裁剪回归。
- 修复（2026-12-25，仅本机配置，不改代码/版本/安装包）：备份配置为 `E:\app\输入法\backup\config-before-renderer-fix.toml`，将 `%APPDATA%\Qingjian\config.toml` 的 `renderer` 改为 `"qingjian"`；配置热加载后日志确认 `配置已热加载` 与 `候选窗口与状态条使用青简渲染器`，主题 `slate` 同时生效。
- 教训：`renderer = "system"` 只是青简渲染器异常时的退路，GDI 画法没有鼠标命中区域；右键置顶/左键/滚轮翻页必须使用默认的青简渲染器。若以后确实需要在 system 渲染下使用鼠标，应按 `doc/UPGRADE.md` 走代码修复（补 GDI 命中区域）并升版本发布，而不是只改文档或配置。

### 3.14 切回青简渲染器后弹出五笔字根虚拟键盘

- 现象：切回 `renderer = "qingjian"` 后右键菜单恢复，但鼠标停在候选/右键时出现带五笔字形的虚拟键盘，影响使用。
- 根因：用户配置 `[general] key_hint = "auto"`，青简渲染器下组句停顿约 700ms（`KeyHintState` 的 `HESITATION`）后会在候选窗旁显示键位提示（混输开启五笔时画五笔字根图）；原先 GDI 渲染器分支 `show_key_hint` 因 `content=None` 或没有 painter 不显示键位提示，所以切回青简渲染器后才显露。
- 修复（2026-12-25，仅本机配置）：备份为 `E:\app\输入法\backup\config-before-keyhint-off.toml`，将 `%APPDATA%\Qingjian\config.toml` 的 `key_hint` 改为 `"off"`；日志确认 `配置已热加载`。设置界面也可在「输入 → 键位提示」选「关闭」。
- 教训：GDI 退路不显示键位提示，切回青简渲染器时会显露 `key_hint = "auto"` 的停顿提示；不需要虚拟键盘的用户应显式关闭 `key_hint`。若以后要保留键位提示但避免遮挡右键菜单，需改代码（如菜单打开时临时隐藏键位提示）并升版本发布。

### 3.16 候选右键菜单点外部不关闭

- 现象：右键菜单可以弹出，但鼠标点菜单外/别的窗口后菜单仍留在屏幕上，不自动消失。
- 根因：菜单窗口是 `WS_EX_NOACTIVATE` 不抢焦点的分层窗口，打开时没有捕获鼠标，收不到焦点变化消息；`menu.rs` 的 `pick()` 点击菜单外时 `item_under_cursor()` 返回 `None` 直接 `return` 不关闭，只有按键、候选窗重画或收起时才关。
- 修复（0.4.3-lite）：打开菜单后 `SetCapture(hwnd)`；`pick()` 光标不在菜单项上时 `close()`；`close()` 中若当前捕获是本窗口则 `ReleaseCapture()`；窗口过程新增 `WM_CAPTURECHANGED | WM_CANCELMODE => close()`。点菜单外只关闭菜单、不穿透该次点击。
- 教训：`WS_EX_NOACTIVATE` 弹出菜单要靠鼠标捕获而不是焦点来判断外部点击；捕获必须成对释放，并处理捕获被系统/其他窗口夺走的情况。

## 4. 架构决策

| 决策 | 内容 |
| --- | --- |
| 裁剪基线 | 从 `v0.4.1`（6b66f9d0）裁剪；历史保留在 `main`（含上游 v0.4.1 之前历史 + 精简提交） |
| 上游同步策略 | 默认按需 cherry-pick/定点取改动（见 `doc/UPGRADE.md`），避免整分支合并复活已删模块；大版本再评估重新裁剪 |
| 分支与发布 | `main` 直接推送 + 基础保护；发版打 `vX.Y.Z-lite` tag + GitHub Release（ASCII 安装包附件），文档与发布流程统一走 `doc/UPGRADE.md` |
| 整句/选择模型边界 | 删除云联想、神经重排、知意；保留 `engine/choice`、`engine/wake.rs` 与 `qingjian-lm` 代码（缺模型走 `NoLanguageModel`） |
| 面板翻译 | `PanelFrame.translate` 保留但固定 `None`，删除云端翻译实现 |
| 更新检查（0.4.2-lite） | 读 `mylxnet/qingjian` GitHub Releases，默认开启；`-lite` 为正常发布版本（仅 `dev` 前缀跳过更新） |
| 界面语言（0.4.2-lite） | 固定简体中文，只编入 `zh-Hans`；保留英文提示/译文/候选/音标 |
| 输入模式（0.4.2-lite） | 仅中文（五笔 86 + 全拼）与英文模式；越南语/第三输入法彻底移除；协议 v13 |
| 统计（0.4.2-lite） | 不展示统计页、不采集 `UsageStats`/`usage-hourly.tsv`；保留学习排序数据与 `input-log.jsonl` |
| 右键菜单关闭（0.4.3-lite） | 菜单打开时捕获鼠标，点菜单外/失去捕获/`WM_CANCELMODE` 自动关闭；点外部不穿透，保留常规右键菜单体验 |
| 渲染器与键位提示 | 默认 `renderer="qingjian"`（鼠标操作、主题依赖它）；`renderer="system"` 仅无鼠标退路；不需要虚拟键盘时 `key_hint="off"` |
| 非 Windows 平台 | 整目录删除，仓库为纯 Windows 分支（保留 `apps/cli`、`apps/settings`、`apps/windows`） |
| 随包数据来源 | 仓库 `data/generated` 为 gitignore，从本机备份安装目录复制所需 6 个 `.qj` 用于构建 |
| 文档位置 | 精简版文档放 `doc/`；`README.md` 已于 2026-12-25 重写为个人精简版主页；上游 `docs/` 保留参考但不逐篇同步 |
| 发布去向 | 推送到自维护仓库 `mylxnet/qingjian`（`main` + tag `vX.Y.Z-lite` + GitHub Release ASCII 安装包附件） |

## 5. 已知限制

1. 旧 `qingjian_tsf-0.4.1-lite.dll`（协议 12）仍被已运行应用加载，安装器已登记重启后删除；重启/注销前 Server 日志会出现一条协议版本不同告警，不影响新启动应用。
2. TSF 3 个布局相关测试因本机键盘布局失败（`layout.rs` 未改动），见 `doc/TEST.md`。
3. 尚未做设置窗口截图/手工走查与用户实机打字验收（T12 待用户执行）。
4. 0.4.2-lite 已发布；0.4.3-lite 已构建安装但尚未提交推送/发布，发布前 0.4.2-lite 用户检查更新不会提示；发布 `v0.4.3-lite` 后旧版本应看到更新提示。
5. 少量编译告警未清理，`clippy` 未跑。
6. `D:\Program Files\Qingjian\licenses` 为空目录（旧 ONNX Runtime 许可已删除）。
7. 备份目录 `E:\app\输入法\backup\Qingjian-0.4.1-installed`（347.61 MB）保留用于回滚，确认稳定后再决定是否删除。

## 6. 待办清单

- [ ] 用户重启应用/注销或重启 Windows 使 0.4.3-lite DLL 生效，确认旧 `qingjian_tsf-0.4.2-lite.dll` 被删除。
- [ ] 用户实测 0.4.3-lite：候选右键菜单正常，点菜单外任意位置立即关闭；无五笔字根虚拟键盘干扰。
- [ ] 用户实机打字验收 T12：中文界面、无统计页、五笔/拼音混输、置顶、英文提示/译文、自动造词正常。
- [x] 提交并推送 0.4.3-lite（`2f6dba49`）、打 `v0.4.3-lite` tag、创建 GitHub Release 并上传 `qingjian-0.4.3-lite-windows-x86_64-setup.exe`（Release API 核对附件 26,635,452 字节一致、非 draft、非 prerelease）。
- [ ] 旧版本（0.4.2-lite）验证更新提示：释放 `v0.4.3-lite` 后，0.4.2-lite 设置「关于」应提示新版（当前安装已是 0.4.3-lite，不再提示）。
- [x] 通过 WSL 提交（不提交 `target/`、`data/generated/`、二进制）并推送 `main`（`e831dd74`，文档发布记录 `1295292a`）。
- [x] 打 tag `v0.4.2-lite`、`gh release create` 上传 `qingjian-0.4.2-lite-windows-x86_64-setup.exe`（26743219 字节）并写中文说明。
- [x] 发布后核对 Releases API：`v0.4.2-lite` 非 draft/非 prerelease，附件名 ASCII 且大小与本地一致，解析字段与 `qingjian-update` 一致（当前版本相同不提示更新）。
- [x] `main` 开启基础保护（禁止强制推送与删除，允许直接推送）。
- [x] 重写 README、新增 `doc/UPGRADE.md` 并全量更新 `doc/` 现有文档（2026-12-25）。
- [x] 提交并推送本轮文档重写 `c5540170`（未改动 tag `v0.4.2-lite` 与已发布 Release 附件）。
- [ ] 收尾删除 `E:\app\输入法\backup\` 下临时检查/测试日志（保留打包脚本/配置与回滚备份；`workspace-test-042.log` 作为测试证据保留）。
- [ ] 可选：清理编译告警、跑 `cargo clippy`。

## 7. 构建、测试、发布命令（完整升级流程见 `doc/UPGRADE.md`）

```powershell
# 环境（Windows 原生，Rust MSVC，国内源）
$env:CARGO_NET_GIT_FETCH_WITH_CLI = 'false'

# 准备随包数据（若 data\generated 不存在，可从备份复制；该目录不入库）
$src = 'E:\app\输入法\backup\Qingjian-0.4.1-installed\data\generated'
$dst = 'e:\app\输入法\qingjian\data\generated'
New-Item -ItemType Directory -Force -Path "$dst\schemes" | Out-Null
Copy-Item -LiteralPath "$src\dict.qj","$src\glossary-en.qj","$src\glossary-zh.qj","$src\english.qj","$src\english-ipa.qj" -Destination $dst -Force
Copy-Item -LiteralPath "$src\schemes\wubi86.qj" -Destination "$dst\schemes\wubi86.qj" -Force

# 测试
Set-Location 'e:\app\输入法\qingjian'
cargo test --workspace -j 4

# 打包（含 release 构建，脚本内部 --locked）
pwsh -File apps\windows\installer\build.ps1
# 仅重打安装包
pwsh -File apps\windows\installer\build.ps1 -SkipBuild

# 静默覆盖安装（注意引号）
Start-Process -FilePath 'e:\app\输入法\qingjian\target\installer\qingjian-0.4.3-lite-windows-x86_64-setup.exe' `
  -ArgumentList '/VERYSILENT /SUPPRESSMSGBOXES /NORESTART /DIR="D:\Program Files\Qingjian"' -Wait

# 启动 Server（必须用 explorer，避免随命令会话结束被杀）
Start-Process -FilePath "$env:WINDIR\explorer.exe" -ArgumentList '"D:\Program Files\Qingjian\qingjian-server.exe"'
```

```bash
# 提交、推送与发布（WSL lxsyzd，用户确认后执行）
cd /mnt/e/app/输入法/qingjian
git remote set-url origin https://github.com/mylxnet/qingjian.git
git add -A && git commit -m "精简版 0.4.3-lite：修复候选右键菜单点外部自动关闭"
git push origin main
git tag v0.4.3-lite && git push origin v0.4.3-lite
gh release create v0.4.3-lite target/installer/qingjian-0.4.3-lite-windows-x86_64-setup.exe \
  --title "青简 0.4.3-lite（个人精简版）" --notes-file doc/RELEASE_NOTES.md
```

## 8. 回滚方法

1. 结束 `qingjian-server.exe`；
2. 用 `E:\app\输入法\backup\Qingjian-0.4.1-installed\` 覆盖回 `D:\Program Files\Qingjian\`（或重新运行官方 0.4.1 安装包）；
3. 用 `E:\app\输入法\backup\config-before-w9.toml` 恢复 `%APPDATA%\Qingjian\config.toml`；
4. 重启 Server 与相关应用。

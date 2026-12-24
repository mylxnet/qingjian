# 测试记录（0.4.2-lite）

- 测试日期：2026-12-24（代码与安装包）；2026-12-25 仅重写 README 与 `doc/` 文档，不改代码、版本与安装包，下方测试结果继续适用。
- 环境：Windows 本机（PowerShell 7），Rust 1.100.0 MSVC（国内 rsproxy 源，`CARGO_NET_GIT_FETCH_WITH_CLI=false`），Inno Setup 7.1.1（`C:\Program Files\Inno Setup 7\ISCC.exe`）
- 代码基线与分支：上游 `v0.4.1`（`6b66f9d0`）→ `lite/0.4.1`（0.4.1-lite）→ 当前 0.4.2-lite；目标仓库 `https://github.com/mylxnet/qingjian`
- 保留的证据：`E:\app\输入法\backup\`（`baseline-typing.txt`、`lite-typing.txt`、`config-before-w9.toml`、`Qingjian-0.4.1-installed\`、`workspace-test-042.log`）

## 1. 代码测试（0.4.2-lite 最终结果）

### 1.1 workspace 测试真实输出

执行：`cargo test --workspace -j 4`（完整日志 `E:\app\输入法\backup\workspace-test-042.log`）

| 包 / 目标 | 0.4.2-lite 结果（括号为 0.4.1-lite 对比） |
| --- | --- |
| bamboo-slip（lib） | 74 passed |
| bamboo-slip-i18n（lib） | 4 passed |
| qingjian-cli | 31 passed |
| qingjian-code | 6 passed |
| qingjian-core | 872 passed（0.4.1-lite 为 889，删除统计/计时/语言相关测试）；集成 `shuangpin` 5 passed |
| qingjian-dictionary | 86 passed |
| qingjian-format | 15 passed |
| qingjian-gloss-gen | 11 passed |
| qingjian-learning | 51 passed（原 59，删除 `usage_stats` 采集测试） |
| qingjian-lm | 11 passed |
| qingjian-platform | 132 passed（原 135，删除界面语言/第三输入法测试）；集成 `config_history` 3、`custom_phrases` 8、`protocol` 18 |
| qingjian-render | lib 51 passed；集成测试合计 42 passed |
| qingjian-settings | 41 passed |
| qingjian-translate | 7 passed |
| qingjian-update | 15 passed（原 13，新增 GitHub Releases 映射/选择测试 2 项，`-lite` 版本比较测试） |
| qingjian-windows-server | lib 78 + bin 1 + `engine_loop` 94 + `ipc_loop` 8 + `pipe` 2（共 183 passed，原 185） |
| qingjian-windows-tsf | 52 passed，3 failed，2 ignored |

合计：**1718 passed，3 failed，2 ignored**（退出码 101，仅因 TSF 既有键盘布局测试失败）。

3 个 TSF 失败项均为键盘布局相关测试且位于未改动的 `apps/windows/tsf/src/com/key/layout.rs`：

- `com::key::layout::tests::punctuation_and_digits_follow_layout`
- `com::key::layout::tests::dead_key_lookup_does_not_change_next_character`
- `com::key::layout::tests::event_reads_thread_layout_and_keyboard_state`

失败信息为本机当前活动键盘布局与测试期望不一致（例如 `Some('+')` vs 期望 `Some('*')`），属本机布局相关的既有环境失败（0.4.1-lite 同样 3 failed），不影响构建与输入；TSF 其余 52 项通过。

### 1.2 编译检查

- `cargo check -p qingjian-platform --tests`：退出码 0。
- `cargo check --workspace --tests`：退出码 0，无错误；仅有少量未使用告警。
- 本次未运行 `cargo clippy`。

## 2. 0.4.2-lite 改动专项核对

| 项目 | 实际结果 | 状态 |
| --- | --- | --- |
| 界面只留简体中文 | 删除 apps/settings、crates/qingjian-core、crates/qingjian-platform 的 de/en/es/ja/vi/zh-Hant 共 18 个 locale 文件；三处 catalog 仅保留 `zh-Hans`；`Config::load` 固定 `set_locale("zh-Hans")`；删除设置侧栏/菜单「界面语言」入口与 `ui_language` 配置字段/测试；`qingjian-settings` 41 项测试通过（标题栏测试改为仅校验「设置」） | 通过 |
| 保留英文提示/译文 | `qingjian-core` 候选语言列表仅保留 `en` 与 `off`；`glossary-en`/`glossary-zh`/`english`/`english-ipa` 仍随包并正常加载；英文相关测试通过 | 通过 |
| 删除越南语输入模式 | 删除 `crates/qingjian-core/src/vietnamese/`、`apps/windows/server/src/dispatch/key/vietnamese.rs`、`crates/qingjian-platform/src/config/third_input_method.rs` 等；`PROTOCOL_VERSION` 12 → 13；移除 `vi` 依赖；server 启动日志已无越南语词表加载 | 通过 |
| 删除统计功能与采集 | 删除设置统计页/侧栏/搜索/图表/样例、`stats` 模块；删除 core `engine/statistics`（Usage/UsageMeter/Typing）与 learning `usage_stats`；生词本去掉连续天数；`%APPDATA%\Qingjian\learning\usage-hourly.tsv` 不存在；启动后 Server 日志不再有 usage 采集相关记录 | 通过 |
| 更新检查改读 GitHub Releases | `qingjian-update` 15 项测试通过（含 GitHub Releases JSON → Index 映射、版本选择、`0.4.1-lite < 0.4.2-lite`、`0.4.1-lite` 非 dev）；`RELEASES_URL = https://api.github.com/repos/mylxnet/qingjian/releases?per_page=20`；用户配置 `[update] check = true`；真实 Release 已发布并核对 API 字段，见 §3.1 | 通过 |
| 随包数据清理 | `assets/levels/` 已从仓库与安装包移除；`build.ps1`/`qingjian.iss` 校验清单与 `[InstallDelete]` 同步 | 通过 |

## 3. 构建、安装与运行实测（0.4.2-lite）

- 构建命令：`pwsh -File apps\windows\installer\build.ps1`，退出码 0；产物 `target\installer\qingjian-0.4.2-lite-windows-x86_64-setup.exe`，大小 **25.50 MB**。
- 覆盖安装：`setup.exe /VERYSILENT /SUPPRESSMSGBOXES /NORESTART /DIR="D:\Program Files\Qingjian"`，退出码 0；卸载记录 `DisplayName = 青简 0.4.2-lite`、`DisplayVersion = 0.4.2-lite`。
- 安装目录：16 个文件，**91.06 MB**（0.4.1-lite 为 18 文件 92.74 MB）；`assets\levels` 已不存在。其中旧 `qingjian_tsf-0.4.1-lite.dll`（3.27 MB）仍被运行中的旧应用加载，安装器已登记重启后删除；重启后预计 15 文件约 87.79 MB。
- Server 启动：通过 `explorer.exe` 启动 `D:\Program Files\Qingjian\qingjian-server.exe`（PID 9696，父进程 explorer，避免 shell 结束被杀），工作集 79.68 MB；日志：
  - `dictionary and learning data loaded entries=344882 learned=1898`
  - `英→中释义表已加载 glosses=44924`
  - `english word list loaded words=94568`
  - `english pronunciations loaded words=117470`
  - `emoji table loaded words=9587`
  - `code scheme loaded id=wubi86 ... entries=89256`
  - `process working set mb=75`
  - 无 `vietnamese*` 加载；
  - 出现一条 `DLL 与 Server 的协议版本不同 ... dll=12 server=13`，属旧 0.4.1-lite DLL 仍在运行进程中的正常提示，重启/注销后加载 0.4.2-lite DLL 消失。
- 配置：`%APPDATA%\Qingjian\config.toml` 已设 `[update] check = true`；旧 `double_shift_input` 等未知键被 serde 忽略。

### 3.1 GitHub 仓库与 Release 核对

- 仓库：`https://github.com/mylxnet/qingjian`，`main` 分支提交 `e831dd74`（“精简版 0.4.2-lite：仅中文界面、移除统计与越南语模式、更新改读 GitHub Releases”）。
- 标签：`v0.4.2-lite`（annotated tag `e1605b27`，指向 `e831dd74`），已推送远程。
- Release：`https://github.com/mylxnet/qingjian/releases/tag/v0.4.2-lite`，标题「青简 0.4.2-lite（个人精简版）」，`draft=false`、`prerelease=false`；说明来自 `doc/RELEASE_NOTES.md`。
- 附件：`qingjian-0.4.2-lite-windows-x86_64-setup.exe`（ASCII 名），GitHub API 返回 `size=26743219`，与本地 `target\installer\` 产物字节数一致；下载地址 `https://github.com/mylxnet/qingjian/releases/download/v0.4.2-lite/qingjian-0.4.2-lite-windows-x86_64-setup.exe`。
- 更新源核对：Releases API 返回字段 `tag_name=v0.4.2-lite`、`prerelease=false`、`draft=false`、`published_at`、`body`、`assets[].name` 与 `qingjian-update` 解析结构一致；当前版本与 Release 相同，不会提示更新；后续发布更高版本 tag 会触发提示。
- 推送权限记录：原细粒度 token 缺 Contents 写权限（403）；换成用户提供的经典 PAT 后仍因历史含 `.github/workflows/audit.yml` 缺 `workflow` 权限被拒；用户补勾 `workflow` 后推送成功。

## 4. 0.4.1-lite 历史性能数据（保留对照）

- CLI 逐键计时（同一机器、同一用户学习文件）：基线最慢 5.75–306.84 ms、平均 3.27–79.77 ms → 0.4.1-lite 最慢 2.35–12.52 ms、平均 1.26–6.25 ms；引擎就绪 143 ms → 106 ms。
- 安装目录：旧 0.4.1 为 235 文件 347.61 MB → 0.4.1-lite 92.74 MB（18 文件，含待重启删除的旧 DLL）→ 0.4.2-lite 91.06 MB（16 文件，含待重启删除的旧 DLL）。
- 安装包：0.4.1-lite 25.79 MB → 0.4.2-lite 25.50 MB。
- Server 工作集：0.4.1-lite 约 78.80 MB → 0.4.2-lite 79.68 MB（同一量级，差异属波动）。

## 5. 功能验收（T5–T12）

| 编号 | 验证方式 / 结果 | 状态 |
| --- | --- | --- |
| T5 全拼输入 | core 词库/查询/短语测试通过；0.4.1-lite CLI 实测 `nihao`→`你好`、`zhongguo`→`中国`、`shijie`→`世界`；0.4.2-lite 加载用户 learned=1898 | 通过（界面待用户确认） |
| T6 五笔 + 拼音混输/分开输入 | core 混输与码表测试通过；启动日志 `scheme=五笔（86） + 全拼`；`ggll`/`wqiy` 正常 | 通过（界面待用户确认） |
| T7 学习与置顶/自动造词 | learning 51 项测试通过；`learned=1898` 加载成功；server 上下文菜单/自动组词测试通过 | 通过（界面待用户确认） |
| T8 英文提示与译文/emoji | core/platform/server 相关测试通过；启动日志加载 glossary-en、英中释义 44924、英文词表 94568、音标 117470、emoji 9587 | 通过 |
| T9 设置程序 | `cargo test -p qingjian-settings` 41 项通过；侧栏/搜索无统计与界面语言入口；「关于」版本显示 `0.4.2-lite` 由版本号与编译常量保证 | 通过（界面待用户确认） |
| T10 已删功能无入口 | 代码层已删除云联想/语音/神经/剪贴板/词库下载/统计/越南语/界面语言切换；旧配置残留字段被忽略 | 通过 |
| T11 覆盖升级 | 0.4.2-lite 覆盖安装到原目录成功；`assets/levels` 清理；`displayVersion = 0.4.2-lite` | 通过 |
| T12 用户验收 | 重启应用后由用户亲自打字确认中英切换与统计页消失、无卡顿 | **待用户执行** |

## 6. 已知限制

1. 旧 `qingjian_tsf-0.4.1-lite.dll`（协议 12）仍被运行中的应用加载，需重启相关应用/注销/重启 Windows 后彻底删除；期间与 0.4.2-lite Server（协议 13）会各打一条协议版本不同日志，重启后消失。
2. TSF 的 3 个键盘布局测试失败属未改动文件的既有环境差异，不影响构建与输入。
3. `cargo check` 仍有少量未使用告警，`clippy` 未跑。
4. 首个 GitHub Release `v0.4.2-lite` 已发布，当前版本相同不提示更新；后续发新 tag 后才可观察更新提示。`gh` 与 `git` 在 WSL `lxsyzd` 中执行，Windows 侧无 `git`。
5. 根 `README.md` 已重写为 0.4.2-lite 个人精简版主页；上游 `docs/` 保留作参考但未逐篇同步，精简版以 `README.md` 与 `doc/` 为准。

## 7. 文档重写校对（2026-12-25）

- 重写根 `README.md`；新增 `doc/UPGRADE.md`；更新 `doc/DESIGN.md`、`PROJECT.md`、`PROJECT_STATE.md`、`TEST.md`、`CHANGELOG.md`、`DEPLOY.md`、`RELEASE_NOTES.md`。
- 本轮不改代码、协议、版本号、安装包与已发布 Release；版本仍为 `0.4.2-lite`，安装包仍为 26,743,219 字节。
- 校对项：版本号一致（README/doc/三处 Cargo.toml）、文档相对链接存在、命令/路径与当前仓库一致、过期状态（待提交/无 Release/check=false 等历史表述已标注为历史或更新）、`git status` 仅包含文档改动。

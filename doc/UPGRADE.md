# 后续升级手册（0.4.3-lite 起适用）

本文是 `mylxnet/qingjian` 个人精简版的统一升级入口，覆盖两条升级链路：

1. **自己发版升级**：在精简版上改代码/文档后，升版本、测试、打包、覆盖安装、提交 `main` 并发布 GitHub Release；
2. **同步上游升级**（可选）：需要跟 `qingjian-team/qingjian` 的新修复或新版本时，按精简边界有选择地合并。

配套文档：[DEPLOY.md](DEPLOY.md)（环境与安装命令）、[TEST.md](TEST.md)（测试与已知限制）、[PROJECT_STATE.md](PROJECT_STATE.md)（状态与踩坑）、[CHANGELOG.md](CHANGELOG.md)、[DESIGN.md](DESIGN.md)。

## 1. 版本与发布基线

- 当前版本：`0.4.3-lite`（三处 Cargo 版本、Cargo.lock、安装包、文档一致）
- 上游基线：`qingjian-team/qingjian` `v0.4.1`（提交 `6b66f9d0`）
- 协议版本：`PROTOCOL_VERSION = 13`（`crates/qingjian-platform/src/protocol/mod.rs`，0.4.3-lite 未变）
- 自维护仓库：<https://github.com/mylxnet/qingjian>（`main` 已开启基础保护：禁强推/禁删除，允许直接推送）
- 已发布：`v0.4.3-lite`，Release <https://github.com/mylxnet/qingjian/releases/tag/v0.4.3-lite>，附件 `qingjian-0.4.3-lite-windows-x86_64-setup.exe`（26,635,452 字节，与本地一致）；`main` 功能提交 `2f6dba49`
- 历史发布：`v0.4.2-lite`，Release <https://github.com/mylxnet/qingjian/releases/tag/v0.4.2-lite>，附件 `qingjian-0.4.2-lite-windows-x86_64-setup.exe`（26,743,219 字节）
- 版本命名：`0.MINOR.PATCH-lite`，tag 为 `v0.Y.Z-lite`；更新检查按 tag 去 `v` 后比较，`-lite` 是正常发布版本（仅 `dev` 前缀不检查更新）。

| 版本 | 日期 | 代码基线 | 安装包 / Release |
| --- | --- | --- | --- |
| 0.4.1-lite | 2026-12-24 | 上游 `v0.4.1` 裁剪（最终并入 `e831dd74`） | 本机覆盖安装验证，未单独发布 Release |
| 0.4.2-lite | 2026-12-24 | `main` `e831dd74`（文档 `64ad9607` 后） | `v0.4.2-lite`，附件 25.50 MB / 26,743,219 字节 |
| 0.4.3-lite | 2026-12-25 | `main` `2f6dba49`（右键菜单点外部自动关闭） | `v0.4.3-lite`，附件 25.40 MB / 26,635,452 字节，Release <https://github.com/mylxnet/qingjian/releases/tag/v0.4.3-lite> |
| 下个版本 | 待定 | `main` | 发版时在表末追加 |

## 2. 自己发版升级：完整 checklist

### 步骤 0：开始前

- 在 Windows 本机确认当前安装可用；需要回滚时保留 `E:\app\输入法\backup\Qingjian-0.4.1-installed\` 与 `%APPDATA%\Qingjian\config.toml` 备份。
- 确认 `data/generated/` 存在 6 个 `.qj`（不入 git）；缺失时按 README「从源码构建」从备份或已安装目录复制。
- 确认环境：PowerShell 7、Rust 1.100.0 MSVC、Inno Setup 7.1.1、WSL `lxsyzd` 中 `git`/`gh` 可用。
- 每次 `cargo` 前设置：`$env:CARGO_NET_GIT_FETCH_WITH_CLI = 'false'`。

### 步骤 1：改代码并决定版本号

- 功能新增、缺陷修复、协议/数据/打包变化 → 递增版本（`0.4.2-lite` → `0.4.3-lite`；修复可升 patch，新功能可升 minor）。
- 纯文档修改通常不升版本；若需要让已安装用户看到新版本，则按功能版本发布。

需要同步改版本号的三处（workspace 根版本不控制 app 版本）：

- `apps/windows/server/Cargo.toml`
- `apps/windows/tsf/Cargo.toml`
- `apps/settings/Cargo.toml`

同时更新：

- `Cargo.lock`：用**不带 `--locked`** 的命令刷新（如 `cargo check --workspace --tests` 或 `cargo build -p qingjian-windows-server`）；之后 `build.ps1` 仍使用 `--locked`。
- 若修改了 `crates/qingjian-update` 的版本逻辑/测试，运行 `cargo test -p qingjian-update`（当前 15 项，覆盖 `0.4.1-lite < 0.4.2-lite`、GitHub Releases 映射）。
- 若改了协议字段：同步 `PROTOCOL_VERSION`（当前 13），并确认 `server`、`tsf`、`settings`、`cli` 一起重编，旧 DLL 需要重启替换。

### 步骤 2：测试

```powershell
Set-Location 'e:\app\输入法\qingjian'
$env:CARGO_NET_GIT_FETCH_WITH_CLI = 'false'
cargo check --workspace --tests
cargo test --workspace -j 4
```

- 基线结果（0.4.3-lite，与 0.4.2-lite 相同）：**1718 passed，3 failed，2 ignored**；3 项失败固定为 `apps/windows/tsf/src/com/key/layout.rs` 的键盘布局测试，属本机布局环境差异（0.4.1-lite 同样失败），不要为此改动 `layout.rs`。
- 若出现新的失败，按 `PROJECT_STATE.md` 的「现象 / 根因 / 修复 / 教训」记录，并更新 `doc/TEST.md`；不要只改测试断言掩盖功能回归。
- 可选：`cargo clippy`、清理未使用告警。

### 步骤 3：构建与打包

```powershell
pwsh -File apps\windows\installer\build.ps1
# 已构建过 release，仅重打安装包：
pwsh -File apps\windows\installer\build.ps1 -SkipBuild
```

- 产物：`target\installer\qingjian-<版本>-windows-x86_64-setup.exe`（ASCII 文件名）。
- 脚本先校验 6 个 `data/generated/*.qj`、`assets/emoji/*.tsv`、`assets/sample/dict.tsv` 与三个 release 产物；缺一项即停止。
- 不要修改/删除 `build.ps1`、`qingjian.iss` 等打包素材；新增或删除随包文件时，必须同时更新 `build.ps1` 校验清单与 `qingjian.iss` 的 `[Files]`/`[InstallDelete]`。

### 步骤 4：本机覆盖安装与实测

1. 备份配置（建议每次发版前保留一份 `config.toml`）。
2. 关闭/结束运行中的 Server：`taskkill /IM qingjian-server.exe /F`。
3. 交互安装或静默安装（目录含空格必须整体加引号）：

```powershell
$setup = 'e:\app\输入法\qingjian\target\installer\qingjian-<版本>-windows-x86_64-setup.exe'
Start-Process -FilePath $setup `
  -ArgumentList '/VERYSILENT /SUPPRESSMSGBOXES /NORESTART /DIR="D:\Program Files\Qingjian"' -Wait
```

4. 启动 Server（必须用 `explorer.exe` 启动，避免随命令会话结束被回收；或直接重启电脑由启动快捷方式拉起）：

```powershell
Start-Process -FilePath "$env:WINDIR\explorer.exe" -ArgumentList '"D:\Program Files\Qingjian\qingjian-server.exe"'
```

5. 核对：
   - 注册表卸载项 `DisplayVersion` 与新版本一致；
   - `%LOCALAPPDATA%\Qingjian\logs\` 最新日志只加载精简数据（无 `vietnamese`/`general.qj`/`onnx` 等）；
   - 进程工作集、安装目录体积记录到 `doc/TEST.md`；
   - 设置「关于」显示新版本号；侧栏无统计/界面语言入口；
   - 如果用户配置存在旧字段（如 `double_shift_input`）不影响加载；确保 `[update] check` 按预期开启/关闭。
6. 旧 `qingjian_tsf-*.dll` 被运行中的应用占用时，安装器会登记重启删除；重启/注销前日志会出现一条协议版本差异告警，属正常现象。

### 步骤 5：同步文档（每版必做）

- `README.md`：当前版本、下载附件名/大小、功能增减、构建产物名（若版本号出现在正文）。
- `doc/CHANGELOG.md`：顶部新增版本条目，按「新增 / 优化 / 修复 / 调整」写清版本号与日期。
- `doc/TEST.md`：测试命令、真实 passed/failed 数、构建/安装/体积/工作集实测、已知限制。
- `doc/RELEASE_NOTES.md`：重写为本版 Release 说明（下载哪个、本版改动、怎么用、前提、已知说明），将作为 GitHub Release 正文。
- `doc/PROJECT_STATE.md`：当前版本、已完成/踩坑、已知限制、待办、构建与发布状态。
- `doc/DESIGN.md` / `doc/PROJECT.md` / `doc/DEPLOY.md`：如有架构、裁剪范围、打包清单、命令变化则同步；本文件（`UPGRADE.md`）的版本表与基线同步追加。
- 文档不保留过期状态；历史版本信息可保留但标注清楚。

### 步骤 6：提交并推送 `main`

Windows 无 `git`，统一在 WSL `lxsyzd` 执行；提交信息用中文。`main` 已有基础保护（禁强推/禁删除），正常直接推送可用。

```bash
cd /mnt/e/app/输入法/qingjian
git status --short
# 确认不包含 target/、data/generated/、exe/dll/安装包
git add -A
git commit -m "精简版 <版本>：简要说明改动"
git push origin main
```

注意：

- 二进制安装包不入库，只作为 Release 附件；
- 如果本次改动触及 `.github/workflows/`，经典 PAT 需要 `repo` + `workflow` 权限；一般代码/文档改动只需 `repo`；
- 凭据保存在 WSL 的 `~/.config/gh/hosts.yml`，不要把 token 写进脚本、命令历史或文档。

### 步骤 7：打 tag 并发布 GitHub Release

```bash
cd /mnt/e/app/输入法/qingjian
git tag -a v<版本> -m "青简 <版本> 个人精简版"
git push origin v<版本>

gh release create v<版本> \
  target/installer/qingjian-<版本>-windows-x86_64-setup.exe \
  --title "青简 <版本>（个人精简版）" \
  --notes-file doc/RELEASE_NOTES.md
```

发布后核对：

```bash
gh release view v<版本>
curl -sS -H "Accept: application/vnd.github+json" \
  "https://api.github.com/repos/mylxnet/qingjian/releases?per_page=20" | head -c 600
```

- Release 的 `tag_name`、`draft=false`、`prerelease=false` 正确；
- 附件名为 ASCII，大小与本地安装包一致；
- 用旧版本（例如 0.4.2-lite）打开设置「关于」能看到新版提示（更新检查读 Releases API，只提示不自动下载）；当前版本与 Release 相同则不提示更新。
- 本版起，候选右键菜单打开后点击菜单外任意位置会自动关闭（`menu.rs` 捕获鼠标并处理 `WM_CAPTURECHANGED`/`WM_CANCELMODE`），升级后可用右键验证。

### 步骤 8：回滚

- 新版本有问题时：结束 `qingjian-server.exe` → 用 `E:\app\输入法\backup\Qingjian-0.4.1-installed\` 覆盖 `D:\Program Files\Qingjian\`（或运行旧版安装包）→ 用备份恢复 `%APPDATA%\Qingjian\config.toml` → 重启 Server/注销。
- 不要用 `git push --force` 改写已发布的 `main`（基础保护也会拒绝）；如需回退代码，使用新提交 revert 并重新发版本。

## 3. 同步上游升级（可选）

当前仓库历史包含上游 `v0.4.1`（`6b66f9d0`），可添加 upstream 远程按需跟进：

```bash
cd /mnt/e/app/输入法/qingjian
git remote add upstream https://github.com/qingjian-team/qingjian.git
git fetch upstream --tags
git log --oneline v0.4.1..v<上游版本> -- crates/qingjian-core crates/qingjian-platform apps/windows apps/settings
```

### 3.1 同步方式对比

| 方式 | 适用场景 | 优点 | 缺点 | 建议 |
| --- | --- | --- | --- | --- |
| **定点 cherry-pick / 按路径取改动** | 上游某个修复、性能优化、输入质量改进 | 冲突面小；不会把已删的云/多语言/统计/非 Windows 代码重新带回来；便于逐项验证 | 需要自己挑 commit，跨模块大改动较费时 | **默认推荐** |
| **整分支 merge 上游 tag** | 上游大版本重构、精简边界也要变化 | 一次跟齐上游，历史清晰 | 会大量复活已删除模块与配置，冲突集中在裁剪过的文件，必须重新清理并全量回归 | 仅大版本或准备充分时使用 |
| **基于上游新 tag 重新裁剪** | 上游架构大改、lite 历史难以合并 | 结果最干净，可与当前精简目标重新对齐 | 一次性成本最高，需要重做 0.4.1/0.4.2 的裁剪与验证 | 大版本且合并成本失控时使用 |

### 3.2 定点同步步骤（推荐）

1. 从 `main` 切分支：`git switch -c sync/v<上游版本>-lite main`；
2. 按 `git log`/上游 CHANGELOG 选出需要的 commit，`git cherry-pick <sha>`；或对少量路径：
   `git checkout v<上游版本> -- path/to/file` 后人工核对（注意不要把已删模块带回来）；
3. 若上游改了 `PROTOCOL_VERSION` 或协议字段，按上游递增并同步 `server`/`tsf`/`settings`/`cli`；
4. 重新核对 `Cargo.toml` / `Cargo.lock` 与依赖许可证（不要引入付费/受限组件；保持国内源可用）；
5. 核对随包数据与打包清单：`data/generated` 6 个文件是否仍兼容；若 `.qj` 格式变化，用上游工具重新生成/从新版本安装目录复制，并更新 `build.ps1`、`qingjian.iss`；
6. 运行测试，确认结果符合 `doc/TEST.md` 基线（仅允许既有 3 个 TSF 布局环境失败）；
7. 按第 2 节步骤升 lite 版本、更新文档、打包、安装验证、提交/推送/发布。

### 3.3 必须守住的精简边界（防止升级复活已删功能）

同步后检查以下内容仍保持删除/精简状态，否则重新清理并补测试：

- 代码/crate：`qingjian-predict`、`qingjian-voice`、`qingjian-neural`、`qingjian-clipboard*`、`qingjian-download`、`apps/clipboard`、`apps/windows/settings`、`apps/macos`、`apps/linux`、`apps/android`、`tools/dict-convert`、32 位 DLL；
- 输入模式：无越南语/第三输入法；协议无 `vietnamese*`、`double_shift_input`、`ThirdInputMethod`；仅中/英模式；
- 界面语言：三处 `locales/` 仅保留 `zh-Hans`，设置无界面语言切换、无 `ui_language` 配置；
- 统计：无设置统计页/入口、无 `engine/statistics`/`usage_stats`，不写 `usage-hourly.tsv`；保留学习排序与 `input-log.jsonl`；
- 资源数据：无 `assets/levels`、`vietnamese*.qj`、`general.qj`、`idioms.qj`、`zhangju-full.qjm`、`codes/*.qj`、`onnxruntime`；保留 6 个 `.qj`、emoji、sample；
- 更新检查：`qingjian-update` 读 `mylxnet/qingjian` Releases，默认 `check = true`，`DOWNLOAD_URL` 指向本仓库 Releases；`-lite` 正常比较；
- 兼容性：旧配置未知字段被忽略；`[dictionaries] domains=[]`、`[update] check=true`。

### 3.4 冲突热点文件

- 打包/安装：`apps/windows/installer/build.ps1`、`qingjian.iss`；
- 配置/协议：`crates/qingjian-platform/src/config/{mod.rs,general/mod.rs,update/mod.rs}`、`src/protocol/mod.rs`；
- 引擎：`crates/qingjian-core/src/{lib.rs,engine/mod.rs}`、`crates/qingjian-learning/src/lib.rs`；
- 设置：`apps/settings/src/{main.rs,page_id.rs,view/sidebar/*,view/pages/language.rs,view/parts/menus.rs}`；
- Server/TSF：`apps/windows/server/src/dispatch/*`、`apps/windows/tsf/src/com/*`；
- 更新：`crates/qingjian-update/src/{index/fetch.rs,version.rs}`；
- 版本：三处 app `Cargo.toml`、`Cargo.lock`。

## 4. 常见问题排查

| 现象 | 根因 | 处理 |
| --- | --- | --- |
| 覆盖安装后打不开输入法 | 静默安装不拉起 Server；命令会话启动的 Server 随会话被回收 | 用 `explorer.exe` 启动 Server 或重启电脑；见 `PROJECT_STATE.md` §3.9 |
| 日志报 DLL 与 Server 协议版本不同 | 运行中的应用仍加载旧 DLL | 注销/重启 Windows；确认安装目录旧 DLL 重启后被 `DeleteStaleDlls` 清除 |
| 打包报 `--locked` 与 Cargo.lock 不一致 | 改了版本号但未刷新 lock | 先不带 `--locked` 跑 `cargo check --workspace --tests`，再打包 |
| 打包报缺数据文件 | `data/generated` 不入 git，本机缺失或清单不一致 | 按 README 从备份/已安装目录复制 6 个 `.qj`；修改随包清单时同步 `build.ps1`/`qingjian.iss` |
| 静默安装后装到 `D:\Program` | `/DIR` 路径含空格未整体加引号 | 卸载误装副本后按 DEPLOY.md 的整串参数重装 |
| 推送 403 / workflow 被拒 | PAT 权限不足 | 经典 PAT 需 `repo`（改 workflow 时还需 `workflow`）；细粒度 PAT 需目标仓库 Contents=Read and write |
| `cargo test` 3 个 TSF 布局测试失败 | 本机活动键盘布局与断言不一致，文件未改 | 属既有环境差异，记录即可；不要改 `layout.rs` 掩盖 |
| 候选框右键无反应（左键/滚轮也失效） | `[general] renderer = "system"`：GDI 画法无命中区域，鼠标事件整窗穿透 | 设置「输入」或 `config.toml` 改回 `renderer = "qingjian"` 并热加载/重启；见 `PROJECT_STATE.md` §3.13 |
| 停顿/右键时弹出带五笔字形的虚拟键盘 | 青简渲染器下 `[general] key_hint = "auto"` 在组句停顿约 700ms 后显示键位提示（五笔字根） | 设置「输入 → 键位提示」选关闭，或 `config.toml` 改 `key_hint = "off"`；见 `PROJECT_STATE.md` §3.14 |
| 更新检查没有提示 | 当前版本等于最新 Release，或网络/API 失败 | 用 Releases API 核对 `tag_name` 与当前版本；只有更高版本才提示 |
| 旧配置出现未知字段 | 旧版字段（`double_shift_input` 等）仍在 | serde 自动忽略；无需处理，可按需清理 |

## 5. Release 说明模板（写入 `doc/RELEASE_NOTES.md`）

```markdown
# 青简 <版本>（个人精简版）

基于上游 qingjian-team/qingjian v0.4.1 裁剪的 Windows x64 自用精简版。

## 下载哪个

- 附件：qingjian-<版本>-windows-x86_64-setup.exe（约 xx MB，64 位 Windows 安装包）。

## 本版改动

- 新增：
- 优化：
- 修复：
- 调整：

## 怎么用

1. 运行安装包，按向导安装；覆盖旧版会保留配置与学习数据。
2. 按提示注销或重启 Windows，使新的 TSF DLL 生效。
3. 静默安装后请重启电脑或通过开始菜单启动快捷方式启动 qingjian-server.exe。

## 前提

- Windows 10/11 x64；自构建、未签名，仅自用。
```

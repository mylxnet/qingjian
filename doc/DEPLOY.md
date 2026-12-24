# 部署手册（0.4.3-lite Windows 精简版）

> 本文提供环境、打包、安装与 GitHub 发布的具体命令；后续每次升级的完整顺序与检查项统一按 [UPGRADE.md](UPGRADE.md) 执行。个人精简版主页见根 [README.md](../README.md)。

## 1. 部署目标

- 目标机器：Windows 10/11 x64（仅打包 64 位）。
- 安装目录：`D:\Program Files\Qingjian`（沿用原 0.4.1 的 AppId 与卸载记录，覆盖安装以保留配置与学习数据）。
- 安装包：`target\installer\qingjian-0.4.3-lite-windows-x86_64-setup.exe`（25.40 MB / 26,635,452 字节）。
- 自维护仓库：`https://github.com/mylxnet/qingjian`（`main` 分支 + `vX.Y.Z-lite` tag + GitHub Release 附件）。

## 2. 构建前准备

### 2.1 工具链

- Rust 1.100.0 MSVC（本机已配国内 rsproxy 源）。
- Inno Setup 7.1.1（打包用）：
  - 官方 64 位安装包：`https://github.com/jrsoftware/issrc/releases/download/is-7_1_1/innosetup-7.1.1-x64.exe`
  - 静默安装：`Start-Process -FilePath <安装包> -ArgumentList '/VERYSILENT','/SUPPRESSMSGBOXES','/NORESTART','/SP-' -Wait`
  - 安装后 `ISCC.exe` 位于 `C:\Program Files\Inno Setup 7\ISCC.exe`，`build.ps1` 会自动查找或读取 `QINGJIAN_ISCC`。

### 2.2 随包数据

`data/generated/` 不入 git。若仓库中没有，可从备份安装目录复制所需文件（不联网、不下载）：

```powershell
$src = 'E:\app\输入法\backup\Qingjian-0.4.1-installed\data\generated'
$dst = 'e:\app\输入法\qingjian\data\generated'
New-Item -ItemType Directory -Force -Path "$dst\schemes" | Out-Null
Copy-Item -LiteralPath "$src\dict.qj","$src\glossary-en.qj","$src\glossary-zh.qj","$src\english.qj","$src\english-ipa.qj" -Destination $dst -Force
Copy-Item -LiteralPath "$src\schemes\wubi86.qj" -Destination "$dst\schemes\wubi86.qj" -Force
```

需要同时存在的还有仓库自带资源：`assets\emoji\emoji-{zh,en}.tsv`、`assets\sample\dict.tsv`（`assets\levels` 已在 0.4.2-lite 删除）。

### 2.3 构建环境变量

```powershell
$env:CARGO_NET_GIT_FETCH_WITH_CLI = 'false'
Set-Location 'e:\app\输入法\qingjian'
```

若改过版本号，先不带 `--locked` 跑一次 `cargo check`/`cargo build` 刷新 `Cargo.lock`，再使用 `--locked`。

## 3. 构建与打包

```powershell
# 完整：校验数据 + release 构建（server/tsf/settings）+ iscc 打包
pwsh -File apps\windows\installer\build.ps1

# 仅重打安装包（已构建过 target\release）
pwsh -File apps\windows\installer\build.ps1 -SkipBuild
```

产物：`target\installer\qingjian-0.4.3-lite-windows-x86_64-setup.exe`（ASCII 文件名，版本来自 `apps\windows\server\Cargo.toml` = `0.4.3-lite`；SHA256 `814BF19B34851FCC618480C708E6BE752A7FC84FEC737EEC8094BB77DDFD31F7`）。

说明：

- 脚本会先校验数据文件与 `target\release` 产物（`qingjian_tsf.dll`、`qingjian-server.exe`、`qingjian-settings.exe`），缺一个即停止。
- 本机不签名；`QINGJIAN_UIACCESS=0`。如后续需要签名，使用 `-Sign`（沿用上游脚本能力）。
- 构建脚本与配置（`build.ps1`、`qingjian.iss`）必须保留，不要随构建清理删除。

## 4. 覆盖安装步骤（本机已执行 0.4.2-lite、0.4.3-lite）

1. **数据备份**
   - `D:\Program Files\Qingjian` → `E:\app\输入法\backup\Qingjian-0.4.1-installed\`
   - `%APPDATA%\Qingjian\config.toml` → `E:\app\输入法\backup\config.toml`
2. **修正用户配置** `%APPDATA%\Qingjian\config.toml`
   - `[dictionaries] domains = []`
   - `[update] check = true`（0.4.2-lite 默认开启，读取 `mylxnet/qingjian` GitHub Releases）
   - 旧 `[predict]`、`[model]`、`[clipboard]`、`double_shift_input` 等段/键可保留，程序忽略未知字段。
3. **停止正在运行的 Server**
   - `taskkill /IM qingjian-server.exe /F`
4. **静默安装（目录含空格必须带引号）**

```powershell
$setup = 'e:\app\输入法\qingjian\target\installer\qingjian-0.4.3-lite-windows-x86_64-setup.exe'
Start-Process -FilePath $setup `
  -ArgumentList '/VERYSILENT /SUPPRESSMSGBOXES /NORESTART /DIR="D:\Program Files\Qingjian"' -Wait
```

交互安装则直接双击安装包，确认目录为 `D:\Program Files\Qingjian`，完成后按提示注销/重启（用于旧 DLL 卸载与 TSF 生效）。

5. **启动 Server**：静默安装不会点击完成页 `NextButtonClick`，不会自动起 Server；请通过资源管理器/登录自启快捷方式启动 `D:\Program Files\Qingjian\qingjian-server.exe`，或直接重启电脑由 `{commonstartup}\青简 Server.lnk` 拉起。不要从临时终端会话直接拉起后当成常驻（会话结束可能被回收）。

```powershell
Start-Process -FilePath "$env:WINDIR\explorer.exe" -ArgumentList '"D:\Program Files\Qingjian\qingjian-server.exe"'
```

## 5. 安装后验证

```powershell
# 进程与工作集
Get-Process qingjian-server | Select-Object Id,@{n='WorkingSetMB';e={[math]::Round($_.WorkingSet64/1MB,2)}}

# 启动日志（最新一份）
$dir = Join-Path $env:LOCALAPPDATA 'Qingjian\logs'
$log = Get-ChildItem $dir | Sort-Object LastWriteTime -Descending | Select-Object -First 1
Get-Content -LiteralPath $log.FullName -Encoding utf8 | Select-Object -First 30

# 安装目录体积与文件
(Get-ChildItem 'D:\Program Files\Qingjian' -Recurse -File | Measure-Object Length -Sum).Sum / 1MB
```

另可在 Windows「应用和功能」确认「青简」版本为 `0.4.3-lite`、安装位置为 `D:\Program Files\Qingjian`。

验收标准：

- 启动日志只有 `dict.qj`、`glossary-en.qj`（及英中释义）、`english.qj`、`english-ipa.qj`、emoji、`wubi86.qj` 等加载，无 `general.qj`/`idioms.qj`/`domain-*`/`vietnamese`/`stroke`/`trigram`/ONNX；
- 无 `usage-hourly.tsv` 等统计采集文件生成；
- 安装目录约 91 MB（含待重启删除的旧 DLL；重启清理后约 87.79 MB / 15 文件）；
- 设置界面全中文，无「统计」页与「界面语言」入口，「关于」显示 `0.4.3-lite`；候选右键菜单点外部可自动关闭（0.4.3-lite 新增）；
- 用户实际打字：五笔与拼音可混输、可分开输入，学习/右键置顶生效，英文提示与译文正常，自动造词生效，候选不卡顿。

## 6. 升级清理说明

安装器 `[InstallDelete]` 与 `[Code]`（`RetireLoadedDll`、`DeleteStaleDlls`、`DeleteLegacyRuntimeDirs`）会在覆盖安装时清理：

- `qingjian-clipboard.exe`、`qingjian-settings-legacy.exe`、`onnxruntime.dll`、`licenses\onnxruntime*`、`qingjian_tsf-*-x86.dll`；
- 旧 WinUI 设置运行时 31 个根目录文件与所有语言资源目录（保留 `data`/`assets`/`licenses` 目录）；
- `data\generated\zhangju-full.qjm`、`dicts\`、`codes\`、`vietnamese*.qj`、`assets\stroke\`、`assets\levels\`、旧版其他语种释义表/TSV；
- 旧版 `qingjian_tsf-*.dll` 若仍被占用，安装器登记重启后删除。

## 7. 回滚

1. 结束 `qingjian-server.exe`；
2. 将 `E:\app\输入法\backup\Qingjian-0.4.1-installed\` 覆盖回 `D:\Program Files\Qingjian\`（或用官方 0.4.1 安装包重新安装以恢复注册信息）；
3. 将 `E:\app\输入法\backup\config-before-w9.toml` 覆盖回 `%APPDATA%\Qingjian\config.toml`；
4. 恢复被删的两个 `domain-*.qj` 时，可从备份/官方渠道重新下载（用户已确认本次直接删除）；
5. 重启 Server 或注销重登。

## 8. Git 提交与发布到 GitHub（WSL `lxsyzd`）

Windows 本机无 `git`/`gh`，统一在 WSL 执行；`gh` 已登录 `mylxnet`。提交前与推送前需用户确认。二进制安装包不入库，仅作为 Release 附件上传。

```bash
cd /mnt/e/app/输入法/qingjian

# 目标远程（自维护仓库）
git remote set-url origin https://github.com/mylxnet/qingjian.git

# 确认待提交内容（不得包含 target/、data/generated/、二进制）
git status --short
git add -A
git commit -m "精简版 0.4.3-lite：修复候选右键菜单点外部自动关闭"

# 推送 main 与语义化 tag
git push origin main
git tag v0.4.3-lite
git push origin v0.4.3-lite

# 创建 Release 并上传 ASCII 附件
gh release create v0.4.3-lite \
  target/installer/qingjian-0.4.3-lite-windows-x86_64-setup.exe \
  --title "青简 0.4.3-lite（个人精简版）" \
  --notes-file doc/RELEASE_NOTES.md
```

> 本机已执行：0.4.2-lite（2026-12-24，`main` `e831dd74`，tag `v0.4.2-lite`，Release <https://github.com/mylxnet/qingjian/releases/tag/v0.4.2-lite>，附件 26743219 字节）；0.4.3-lite（2026-12-25，`main` `2f6dba49`，tag `v0.4.3-lite`，Release <https://github.com/mylxnet/qingjian/releases/tag/v0.4.3-lite>，附件 `qingjian-0.4.3-lite-windows-x86_64-setup.exe` 26635452 字节，与本地一致）。经典 PAT 需同时具备 `repo` 与 `workflow` 权限（历史含 `.github/workflows`）。后续版本递增版本号后重复本节，替换 tag/附件名即可。

发布后核对：

- `gh release view v0.4.3-lite` 显示 tag 与 ASCII 附件；
- 浏览器/`curl -H "Accept: application/vnd.github+json" https://api.github.com/repos/mylxnet/qingjian/releases?per_page=20` 返回该 Release，`tag_name = v0.4.3-lite`；
- 安装 0.4.3-lite 后设置「关于」页显示 `0.4.3-lite`，更新检查不提示更新（当前版本与 Release 一致）；0.4.2-lite 用户再次检查更新应能看到 `v0.4.3-lite` 提示；后续发新版本时递增 `X.Y.Z-lite` 并打对应 tag 即可收到提示。

## 9. 注意事项

- `data/generated` 与 `target` 不进版本库；安装包只作为本地构建产物与 GitHub Release 附件（附件名须为 ASCII）。
- 打包完成或交付后清理临时日志，保留 `build.ps1`、`qingjian.iss` 等打包素材。
- 旧 `qingjian_tsf-0.4.1-lite.dll` 若仍被运行中的应用占用，重启/注销后自动删除；期间协议 12 与 Server 协议 13 不一致告警属正常现象。
- 用户配置 `[general] renderer` 应保持 `"qingjian"`；`"system"` 仅是渲染器异常时的 GDI 退路，没有候选框鼠标命中区域（右键菜单、左键点选、滚轮翻页会失效），详见 `PROJECT_STATE.md` §3.13。不需要五笔/双拼虚拟键盘提示时，将 `[general] key_hint` 设为 `"off"`（或在设置「输入 → 键位提示」关闭），否则青简渲染器下停顿约 700ms 会弹出键位提示，详见 §3.14。

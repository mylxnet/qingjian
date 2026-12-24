# 青简 0.4.3-lite 个人精简版 设计方案

> 基于上游 qingjian-team/qingjian `v0.4.1`（提交 6b66f9d0，2026-12-09）裁剪的个人自用 Windows 版，当前版本号 `0.4.3-lite`。
> `0.4.2-lite` 在 `0.4.1-lite` 基础上继续精简：界面只留简体中文（保留英文提示/译文）、删除越南语第三输入模式与日/英词汇等级表、删除统计功能与统计采集，更新检查改读自己的 GitHub 仓库 `mylxnet/qingjian` 的 Releases，并推送发布到该仓库。
> `0.4.3-lite` 在此基础上修复候选右键菜单点菜单外不关闭的问题（鼠标捕获 + 点外部关闭/失去捕获关闭），并记录 `renderer`/`key_hint` 配置注意事项；版本号统一升为 `0.4.3-lite`。
> 本文件记录裁剪方案与决策；`README.md` 已重写为 `0.4.3-lite` 个人精简版主页，后续升级流程见 [UPGRADE.md](UPGRADE.md)。上游原始 `docs/` 保留作参考，不再代表精简版功能。

## 1. 开发目的

- 本机（Windows）现装青简 0.4.1（`D:\Program Files\Qingjian`），使用中感觉打字/候选有卡顿。
- 目标：裁掉不用或不需要的功能与数据，重编一个轻量版本地覆盖安装，解决卡顿并减小安装体积与内存占用。
- 最终体验要求（均为现有功能，精简版保留）：
  1. 五笔与拼音可混输，也可分开输入（纯拼音 / 纯五笔）；
  2. 记住用户习惯，五笔重码时使用频率高的置顶，并支持候选右键置顶；
  3. 输入时有英文提示；
  4. 自动造词（拼音自动造词 + 五笔连续组词）。
- 非目标：不新增功能、不改上游候选算法、不向上游提交 PR。

## 2. 本机现状（裁剪前）

| 项 | 现状 |
| --- | --- |
| 安装位置 | `D:\Program Files\Qingjian`（0.4.1，含 64/32 位 TSF DLL、Server、新版设置、旧版 WinUI 设置、剪贴板、onnxruntime、WinUI 运行时） |
| 配置 | `%APPDATA%\Qingjian\config.toml`（混输 `scheme="pinyin"` + `code="wubi86"`；译文 en；emoji 3；英文候选开；学习开；`[model]`/`[predict]`/`[clipboard]`/`[status_bar]` 关；`renderer="system"`；`input_log=false`） |
| 用户数据 | `%APPDATA%\Qingjian\learning\`（user.tsv 1880 条、user-ngram 16862 条、user-code-words 256KB）；`%LOCALAPPDATA%\Qingjian\downloads\dicts\domain-it-computing.qj`、`domain-places.qj` |
| 随包数据 | dict.qj 15MB、dicts/general.qj 67MB（127 万条）、dicts/idioms.qj、zhangju-full.qjm 80MB、glossary-en.qj 15MB、glossary-zh.qj 2.9MB、english.qj 2.4MB、english-ipa.qj 4.4MB、vietnamese*.qj 9MB、codes/stroke.qj 3MB、schemes/wubi86.qj 1.3MB 等 |
| 日志 | `%LOCALAPPDATA%\Qingjian\logs\server.<日期>.log`，启动加载约 4 秒，工作集 153MB |

## 3. 卡顿诊断结论与基线方案

### 3.1 对已有日志证据的修正

- 日志 `composition ended ... keys=5 ms=1708` 中的 `ms` 由 `qingjian-core` 的 `composition_started`（第一个键按下时）到上屏（commit）计算，是**整段组句总时长，包含人工敲键间隔**，不能直接当作单键延迟；同一日志里 2 键 `ms=50` 也说明这一点。
- 因此"卡顿根因"尚未确认，不能直接把裁剪当作唯一结论。可能来源：
  - 每次按键同步候选查询：混输同时查五笔码表 + 拼音词库（基础词库 34 万 + 附加词库 127 万 + 学习数据）、排序与多轮重排、译文标注、英文候选/补全、emoji 等；
  - 整句/三元模型路径（80MB 模型，`[model] enabled=false` 仍随包加载三元模型，供整句与选词打分）；
  - TSF DLL ↔ Server IPC 与宿主应用上屏（Electron 类应用）、候选窗绘制（当前 `renderer="system"`）；
  - `learning` 等异步重打分（后台线程，一般不在热路径）。

### 3.2 诊断与测量（改代码前先做）

1. **基线测量**：在 v0.4.1 基线上用 debug 构建/临时插桩记录每次按键 `Engine::query` 的 `Timings`（parse / lookup / rank）与总耗时、IPC 往返时间；
2. **CLI 对照**：用 `apps/cli`（逐键计时）以相同词库/配置测混输与纯拼音，分离 Core 计算耗时与外壳开销；
3. **裁剪后复测**：同场景对比启动加载各阶段耗时、工作集、按键耗时 P50/P95；
4. 若定位到宿主应用或渲染问题，则单独立项处理并记录到 `PROJECT_STATE.md`，不靠删功能掩盖。

**预期收益（待实测验证）**：不加载 127 万条附加词库、80MB 三元模型与相关排序/整句路径，可减少启动时间、工作集和每键 lookup/rank 开销；安装目录数据体积减少约 159MB（不含产物裁剪）。

## 4. 技术栈与构建环境

| 项 | 选型 / 环境 |
| --- | --- |
| 语言 | Rust 1.100.0（`rust-toolchain.toml`），edition 2024 |
| 工具链 | `stable-x86_64-pc-windows-msvc`（本机已装 rustc/cargo 1.100.0、VS 2022 BuildTools MSVC 链接器） |
| 构建平台 | Windows 原生（TSF/COM/Win32 为 Windows 专属，不适用 WSL） |
| 安装包 | Inno Setup（本机未装，需补装；`build.ps1` 支持 Inno Setup 7/6 或 `QINGJIAN_ISCC` 指定） |
| 打包脚本 | `apps/windows/installer/build.ps1` + `qingjian.iss`（作为可复用素材保留在仓库） |

## 5. 裁剪方案

### 5.1 删除的 crate / 应用（代码整体删除）

| 模块 | 内容 | 说明 |
| --- | --- | --- |
| `crates/qingjian-predict` | 云联想 `CloudPredictor`、AI 划词/面板翻译、云释义兜底 | 删除 |
| `crates/qingjian-voice` | 火山引擎云端语音识别 | 删除 |
| `crates/qingjian-neural` | 本地神经模型（含章/知意、ONNX Runtime） | 删除，不再下载/打包 `onnxruntime.dll` |
| `crates/qingjian-clipboard`、`crates/qingjian-clipboard-sync` | 剪贴板历史存储、设备同步 | 删除 |
| `crates/qingjian-download` | 词库/模型在线下载（设置「更多词库」页与下载入口） | 删除（用户已裁决） |
| `apps/clipboard` | 青简剪贴板面板（`qingjian-clipboard.exe`） | 删除，不再打包 |
| `apps/windows/settings` | 旧版 WinUI 设置程序及自包含 WinUI 运行时 | 删除，不再编译/打包（新版 `apps/settings` 保留） |
| 非 Windows 平台壳 | `apps/macos`、`apps/linux`、`apps/android`、`apps/ios`、`crates/qingjian-mobile` 及平台专属工具 | 删除（用户已裁决，做成纯 Windows 分支） |
| 32 位 TSF DLL | `i686-pc-windows-msvc` 构建与注册 | 删除 |

> 整句三元模型 `zhangju-full.qjm` 只裁数据、不删 `qingjian-lm` 代码：缺文件时 `LanguageModelFiles::find` 返回 `None`，Server 以 `NoLanguageModel` 启动。

### 5.2 随包数据裁剪

**不再打包（约 159MB）**：

| 数据 | 大小 | 原因 |
| --- | --- | --- |
| `data/generated/zhangju-full.qjm` | 80MB | 整句三元语言模型，用户确认不保留 |
| `data/generated/dicts/general.qj` | 67MB / 127 万条 | 通用扩展词库，用户确认不保留 |
| `data/generated/dicts/idioms.qj` | 0.2MB | 成语词库，用户确认不保留 |
| `data/generated/vietnamese.qj`、`vietnamese-chinese.qj` | 约 9MB | 越南语，未使用 |
| `data/generated/codes/stroke.qj` | 约 3MB | 辅码笔画表（`[aux_code] enabled=false`） |

**保留打包**：`dict.qj`（基础词库）、`glossary-en.qj`（候选旁英文译词）、`glossary-zh.qj`（英文候选旁中文释义）、`english.qj`、`english-ipa.qj`（英文候选/音标）、`schemes/wubi86.qj`（五笔）、`assets/emoji/*.tsv`、`assets/sample/dict.tsv`。（原方案中的 `reigns.tsv`、`chars/*.tsv` 在 0.4.1 实装目录中并不存在；`assets/levels/*` 只给统计页用，0.4.2-lite 删除统计功能后也已从随包与仓库删除。）

**用户目录数据**：删除 `%LOCALAPPDATA%\Qingjian\downloads\dicts\domain-it-computing.qj`、`domain-places.qj`（用户确认直接删除）。

**缺省模型的行为**：`LanguageModelFiles::find` 找不到模型文件返回 `None`，Server 以 `NoLanguageModel` 正常装配启动（不报错）；整句转换失去三元打分，候选依赖词库统计与学习数据。实现后需实测确认混输/整句表现。

**配置兼容**：`Config` 使用 serde 默认行为（忽略未知字段），旧 `config.toml` 中残留的 `[predict]`、`[model]`、`[clipboard]` 段不会导致读取失败；配置模板同步删除这些段与已删除的快捷键项（如 `predict`、`translate_selection`、`translate_panel`）。`[dictionaries]` 默认 `domains` 去掉 `general` / `idioms`；用户本机配置中手动去掉这两个值。

### 5.3 代码清理清单（以 v0.4.1 为基线复核，依据 main 调查）

1. **根 `Cargo.toml`**：`members` 移除 7 个被删成员（predict、voice、neural、clipboard、clipboard-sync、apps/clipboard、apps/windows/settings）；`workspace.dependencies` 移除对应路径依赖。
2. **`crates/qingjian-core`**：
   - 删除 `voice/`（`Transcriber`、`TranscriptEvent`）、`engine/prediction/`（`Predictor`、`Prediction`、策略）、`engine/rescoring/`（神经重打分 worker）、云释义兜底 `engine/gloss/`（`GlossFiller` 及云实现）；清理 `lib.rs` / `engine` 的导出与 `InputSource::Cloud/CloudSentence/Voice` 等枚举分支及对应测试（`engine/tests/cloud`、`panel_translate`、`p2c_placement` 等）。
   - 保留：词库查询、混输（`query_mixed` / `query_code` / `query_phonetic`）、排序、学习（词频/个人 n-gram/自动造词/五笔自动组词/右键菜单置顶）、英文候选/补全/音标、emoji/颜文字/符号、译文标注（`qingjian-translate`）、`v` 模式表达式读系统剪贴板（`shortcut/clipboard.rs`，与已删的剪贴板历史功能无关）。
   - `sentence/language_model.rs` 的 `NoLanguageModel` 保留；三元模型接口可按是否保留 `qingjian-lm` 代码决定（见 §10 决策）。
3. **`crates/qingjian-platform`**：
   - `config`：删除 `predict`（当前直接依赖 `qingjian-predict::PredictConfig`）、`model`、`clipboard` 三个配置模块与 `Config` 字段；`shortcut` 删除 `predict`、`translate_selection`、`translate_panel` 等云端项与模板说明；保留 `translation` / `translation_second`（候选译词快捷键）。
   - `protocol`：如 v0.4.1 的 `ClientMessage` / `ServerMessage` / `InputSettings` 含云联想、语音、剪贴板同步字段，同步删除并递增 `PROTOCOL_VERSION`（Server 与 DLL 同版本重编）。
4. **`apps/windows/server`**：
   - 删除 `dispatch/translate/`（云端划词/面板翻译）、`dispatch/composed/prediction.rs`、`dispatch/rescore/`（本地模型重打分）、`dispatch/key/panel/translate.rs`、`clipboard_process.rs`、`speech.rs` 及相关调用；
   - `main.rs` 移除 `attach_cloud`、`configure_local_model`、`clipboard_process::sync`、模型目录等装配与 Ready 日志里 `cloud=` / `model*` 字段；`Cargo.toml` 移除 `qingjian-predict`、`qingjian-neural`；
   - `assembly`：保留词库/词典/译文/英文/emoji/学习装配；删除旧知意 ngram 清理逻辑（若仅服务神经模型）。
5. **`apps/windows/tsf`**：随协议字段删除同步调整（无对应字段则不改）。
6. **`apps/settings`（新版设置程序）**：
   - 删除页面/模块：云服务页（`view/pages/cloud.rs`）、实验功能中的模型下载（`experimental.rs` 对应部分）、剪贴板页（`settings/clipboard.rs` 等）、`jobs/cloud_test.rs`、`jobs/model_index/`、`jobs/download` 的模型部分、`support` 表中相关登记、相应快捷键行（预测/划词/翻译面板）；
   - 保留：词库导入/禁用、译文、主题、自定义短语等；词库下载（`qingjian-download` 与「更多词库」/下载入口）已裁决删除；
   - 0.4.2-lite 追加：统计页整页删除（`view/pages/stats`、`stats/*`、侧栏与搜索入口、样例截图），界面语言页只固定简体中文；最终侧栏 10 页见 §12；
   - `Cargo.toml` 移除 `qingjian-predict`、`qingjian-clipboard`。
7. **删除非 Windows 平台**：删除 `apps/macos`、`apps/linux`、`apps/android`、`apps/ios`、`crates/qingjian-mobile` 及 `tools/` 中依赖已删 crate 或仅服务其它平台的工具（如依赖 `qingjian-neural` 的 `tools/dict-convert`），同步清理 workspace `members`；`apps/cli` 保留并剥离 `qingjian-predict` / `qingjian-neural` 相关子命令（保留查询、逐键计时、回放，用于本次诊断与验证）。
8. **文档/测试与钩子**：同步修正受影响的 workspace 测试与 `deny.toml`（若删除的 crate 出现在禁止依赖清单中）。

### 5.4 打包与版本号

- **`build.ps1`**：
  - 去掉 `models-fetch.py`、`dicts-fetch.py` 联网取数与已删数据的检查（仅校验保留的随包数据存在）；去掉 `settings-runtime` 暂存与 `fetch-onnxruntime.ps1`；
  - 构建列表改为 `-p qingjian-windows-server -p qingjian-windows-tsf -p qingjian-settings`，去掉 32 位 DLL、`qingjian-clipboard-app`、`qingjian-windows-settings`；
  - 版本读取 `apps\windows\server\Cargo.toml` → `0.4.3-lite`；`-dev` 拼接逻辑不触发；`AppVersionNumeric=0.4.3`；产物 `target\installer\qingjian-0.4.3-lite-windows-x86_64-setup.exe`（ASCII，26,635,452 字节）。
- **`qingjian.iss`**：
  - `[Files]` 移除：32 位 DLL、`qingjian-settings-legacy.exe`、`settings-runtime\*`、`onnxruntime.dll`、`zhangju-full.qjm`、`dicts\general.qj`、`dicts\idioms.qj`、`vietnamese*.qj`、`codes\*.qj`；保留其余数据与 `qingjian-clipboard.exe` 移除；
  - `[Icons]` 移除「青简旧版设置」；`[Run]`、`[UninstallRun]` 移除 32 位注册/反注册与旧版设置相关项；
  - `[InstallDelete]` 增加清理旧版遗留文件（`zhangju-full.qjm`、`data\generated\dicts`、`vietnamese*.qj`、`codes\*.qj`、`qingjian-settings-legacy.exe`、旧 WinUI 运行时文件、`onnxruntime.dll`、旧版 `qingjian_tsf-*-x86.dll`、`qingjian-clipboard.exe` 等），确保覆盖安装后安装目录真实变小；
  - `[InstallDelete]` 同时清掉升级前已下载到安装目录的结果；用户目录 `downloads\dicts\domain-*.qj` 在部署步骤中直接删除。
- **版本号一致**：`apps/windows/server/Cargo.toml`、`apps/windows/tsf/Cargo.toml`、`apps/settings/Cargo.toml` 三处均为 `0.4.3-lite`；设置程序「关于」页读取 `CARGO_PKG_VERSION` 显示；安装包文件名与版本信息为 0.4.3 数字版 + lite 标签。
- **更新检查**：0.4.2-lite 起读本仓库 GitHub Releases（`https://api.github.com/repos/mylxnet/qingjian/releases?per_page=20`），配置模板 `[update] check` 默认 `true`；`-lite` 正常参与版本比较（仅 `dev` 前缀不检查更新），发版流程见 [UPGRADE.md](UPGRADE.md)。

## 6. 功能保留对照（验收口径）

| 用户要求 | 保留的实现 | 备注 |
| --- | --- | --- |
| 五笔 + 拼音混输 / 分开输入 | 配置 `scheme="pinyin"` + `code="wubi86"`；纯拼音 / 纯五笔在设置里切换 | 逻辑不改 |
| 记住使用习惯、重码按频率置顶 | `qingjian-learning`（词频、个人 n-gram、选择权重）参与排序 | 逻辑不改 |
| 右键置顶候选 | 候选右键菜单「置顶/取消置顶/降权/删除」，置顶写入自定义短语 | 逻辑不改，保留 8 条自定义短语 |
| 输入时英文提示 | 英文候选与补全（`english_in_chinese`）、英文音标、`glossary-zh.qj` | 数据保留 |
| 自动造词 | 拼音自动造词 + 五笔连续组词（`[auto_phrase]`） | 逻辑不改 |
| 候选旁英文译文 | `glossary-en.qj` + 译文标注 | 数据保留 |
| emoji / 颜文字 / 符号 | emoji/kaomoji/symbols | 数据保留 |

## 7. 界面变化

- 新版设置程序：删除云服务页、剪贴板页、实验功能里的本地模型下载、对应快捷键录制项；0.4.2-lite 进一步删除「统计」页、侧栏/搜索统计入口与「界面语言」入口；侧栏保留 10 页（输入、候选、语言、外观、快捷键、短语、词库、生词本、高级、关于）；「关于」页版本号显示 `0.4.3-lite`。
- 开始菜单与卸载项：不再有「青简旧版设置」。
- 候选窗、状态条、快捷键面板等主输入界面不变（中英模式，无越南语/第三输入法状态）。

## 8. 构建、部署与回滚

1. **备份**：`D:\Program Files\Qingjian` 整目录备份到 `E:\app\输入法\backup\Qingjian-0.4.1-installed\`；`%APPDATA%\Qingjian\config.toml` 备份到同目录；卸载注册信息保留（覆盖安装）。
2. **安装 Inno Setup**（用于打包；本机已安装 Inno Setup 7.1.1，`ISCC.exe` 位于 `C:\Program Files\Inno Setup 7\ISCC.exe`）。
3. **代码分支与发布**：0.4.1-lite 原在 `lite/0.4.1` 开发；0.4.2-lite 起整理为 `main` 并推送到自维护仓库 `https://github.com/mylxnet/qingjian`（已开基础保护，允许直接推送），发版打 `vX.Y.Z-lite` tag 并创建 GitHub Release。
4. **构建**：Windows 原生 `pwsh -File apps\windows\installer\build.ps1`，产物在 `target\installer\`；完整步骤见 [UPGRADE.md](UPGRADE.md)。
5. **安装**：运行精简安装包覆盖安装到 `D:\Program Files\Qingjian`；按完成页提示注销或重启，用户亲自验证打字效果；静默安装后用 `explorer.exe` 拉起 Server 或重启电脑。
6. **回滚**：停 Server 后用备份目录覆盖原安装目录并重启；或重新运行旧版安装包。
7. **清理**：构建中间产物保留在 `target\`（开发阶段），`doc/` 文档随代码提交；打包脚本与配置保留；临时日志与认证脚本用完即删。

## 9. 测试与文档计划

- **测试**（详见 `doc/TEST.md`）：
  - 代码层：`cargo test` 对保留 crate（core、platform、learning、dictionary、translate 等）跑通；Windows 相关 crate `cargo check`/`clippy`；
  - 行为层：CLI 逐键计时对比、真实打字冒烟（全拼/五笔/混输/译文/英文/emoji/自定义短语/自动造词/右键置顶）；
  - 体验层：用户亲自安装验收，记录启动耗时、工作集、安装目录体积对比。
- **文档**：根 `README.md` 为 0.4.3-lite 个人精简版主页；`doc/` 下维护 `UPGRADE.md`（升级手册）、`DEPLOY.md`、`PROJECT_STATE.md`、`TEST.md`、`CHANGELOG.md`、`RELEASE_NOTES.md`、本 `DESIGN.md` 与 `PROJECT.md`（历史技术方案）；上游 `docs/` 保留参考但不逐篇同步。

## 10. 已确认决策（2026-12-24 用户裁决）

| # | 决策 | 结论 |
| --- | --- | --- |
| 1 | 基线代码 | 从 `v0.4.1` 标签（6b66f9d0）切 `lite/0.4.1` 分支，与已装 0.4.1 一致 |
| 2 | 非 Windows 平台壳与工具 | 删除非 Windows 平台代码，做成纯 Windows 分支 |
| 3 | 更新检查 | 0.4.1-lite：代码保留、默认 `check=false`；0.4.2-lite 改为读 `mylxnet/qingjian` 的 GitHub Releases，默认 `check=true` |
| 4 | 词库下载（`qingjian-download` 与设置入口） | 删除 |
| 5 | 文档位置 | 精简版文档放 `doc/`；2026-12-25 起根 `README.md` 重写为个人精简版主页，新增 `doc/UPGRADE.md`；上游 `docs/` 保留参考不删 |
| 6 | 0.4.2-lite 追加（2026-12-24） | 界面只留简体中文并删界面语言页（保留英文提示/英文候选/音标/候选旁英文译文/emoji）；删越南语输入模式与日/英 levels；删统计页并停止 UsageStats 采集（保留学习与 input-log）；更新改读 `https://github.com/mylxnet/qingjian` Releases；升 `0.4.2-lite`，推 `main` 并发布 Release |
| 7 | 文档体系重写（2026-12-25） | 重写根 `README.md` 为个人精简版主页；新增 `doc/UPGRADE.md` 统一升级手册（自维护发版 + 可选同步上游）；全量校对 `doc/` 现有文档；上游 `docs/` 保留不删；纯文档改动不升版本号 |
| 8 | 0.4.3-lite 修复（2026-12-25） | 候选右键菜单打开时 `SetCapture` 捕获鼠标，点菜单外任意位置/失去捕获/`WM_CANCELMODE` 时自动关闭并释放捕获；菜单外点击不穿透下层窗口；版本升 `0.4.3-lite`；记录 `renderer=system` 无鼠标命中、`key_hint=auto` 弹五笔字根键盘两项配置注意点 |

## 11. 开发计划与变更记录

| 阶段 | 内容 | 产出 |
| --- | --- | --- |
| Step 1 | 需求澄清与确认 | 本方案 §1–§6 已确认 |
| Step 2 | 设计方案 | 本文件，已确认 |
| Step 3 | 界面 Demo | 跳过（界面只做删减，无新界面，已确认跳过） |
| Step 4 | 详细技术方案 | `doc/PROJECT.md`，已确认 |
| Step 5 | 实施 | 已完成 W1–W9（0.4.1-lite）与 0.4.2-lite 追加清理（中文界面、去统计、GitHub 更新） |
| Step 6 | 测试与交付 | 已完成代码测试、0.4.2-lite 覆盖安装与实测，记录于 `doc/TEST.md`；推送 `main` 并发布 GitHub Release |

### 变更记录

| 版本 | 日期 | 说明 |
| --- | --- | --- |
| 0.4.1-lite（设计稿） | 2026-12-24 | 初版设计方案：裁剪范围、诊断方案、打包与回滚、决策点 |
| 0.4.1-lite（实施完成） | 2026-12-24 | 按方案完成代码裁剪与清理、打包脚本改造、安装包构建、覆盖安装与实测；补齐 TEST/CHANGELOG/PROJECT_STATE/DEPLOY 文档 |
| 0.4.2-lite | 2026-12-24 | 界面只留简体中文、删越南语模式与 levels、删统计功能与采集、更新改读 GitHub Releases、推送 main 并发布 Release |
| 0.4.2-lite（文档） | 2026-12-25 | 重写 README、新增 UPGRADE.md、全量更新 doc/ 文档，方便后续自己发版与按需同步上游 |
| 0.4.3-lite | 2026-12-25 | 右键菜单点外部自动关闭；验证 `renderer`/`key_hint` 配置注意事项；升版本打包覆盖安装 |

## 12. 当前功能与文档体系（0.4.3-lite）

- **输入**：五笔 86 + 全拼混输/分开输入、基础词库、自定义短语；学习/置顶/降权/删除、自动造词与五笔组词；中英模式（无越南语/第三输入法）。
- **辅助**：英文提示/补全/音标、候选旁英文译文/中文释义（学习语言可选英语或关闭）、emoji/颜文字/符号、`v` 模式表达式读系统剪贴板；候选右键菜单支持点菜单外任意位置自动关闭（0.4.3-lite）。
- **界面与更新**：简体中文单语言（`zh-Hans`），设置 10 页，无统计页/界面语言页；更新检查读 `mylxnet/qingjian` Releases，默认开启，只提示不自动下载。
- **数据与打包**：随包 6 个 `.qj`（`dict`、`glossary-en`、`glossary-zh`、`english`、`english-ipa`、`schemes/wubi86`）+ emoji + sample；安装包 `qingjian-0.4.3-lite-windows-x86_64-setup.exe`（26,635,452 字节）；安装目录约 91 MB（含待重启删除旧 DLL，重启后约 87.8 MB / 15 文件）。
- **文档**：`README.md`（主页）、`doc/UPGRADE.md`（升级手册，后续发版先看它）、`doc/DEPLOY.md`、`doc/PROJECT_STATE.md`、`doc/TEST.md`、`doc/CHANGELOG.md`、`doc/RELEASE_NOTES.md`、`doc/DESIGN.md`、`doc/PROJECT.md`。

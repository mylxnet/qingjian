# 青简 0.4.3-lite 个人精简版 详细技术方案

> 依据 [DESIGN.md](DESIGN.md)（已确认需求与决策）编写。基线：上游 `v0.4.1`（6b66f9d0）。
> 本文原为 0.4.1-lite 的 Step 4 技术方案（保留作历史基线）；0.4.2-lite 在其上追加：界面只留简体中文（保留英文提示/译文）；删除越南语第三输入模式、日/英词汇等级表与统计功能及采集；更新检查改读 `mylxnet/qingjian` 的 GitHub Releases（默认开启）；版本升 `0.4.2-lite`，推送 `main` 并发布 GitHub Release。
> 0.4.3-lite 追加：修复候选右键菜单点菜单外不关闭（`ui/candidates/menu.rs` 鼠标捕获与关闭），版本升 `0.4.3-lite`；历史 0.4.2 记录保留在下文对应章节。
> 后续升级、打包与发布请以 [UPGRADE.md](UPGRADE.md) 和 [DEPLOY.md](DEPLOY.md) 为准；当前功能最终口径见 [DESIGN.md §12](DESIGN.md#12-当前功能与文档体系042-lite)。

## 1. 范围与已确认决策

- 分支：0.4.1-lite 从 `v0.4.1` 标签切出 `lite/0.4.1` 开发；0.4.2-lite 起整理为 `main`，提交并推送到自维护仓库 `https://github.com/mylxnet/qingjian`（已发布 `v0.4.2-lite`，后续发版流程见 [UPGRADE.md](UPGRADE.md)）。
- 删除代码：`qingjian-predict`、`qingjian-voice`、`qingjian-neural`、`qingjian-clipboard`、`qingjian-clipboard-sync`、`qingjian-download`、`apps/clipboard`、`apps/windows/settings`、非 Windows 平台（`apps/macos`、`apps/linux`、`apps/android`）、32 位 TSF DLL；`tools/dict-convert`（依赖 `qingjian-neural`）。
- 保留代码：`qingjian-core` 输入主链路（混输、排序、学习、译文、英文、emoji、右键菜单、自动造词）、`qingjian-lm`（不随包模型）、`qingjian-update`（0.4.2-lite 起读 `mylxnet/qingjian` 的 GitHub Releases、默认开启检查）、`qingjian-settings`、`apps/windows/server`、`apps/windows/tsf`、`apps/cli`（剥离被删功能后保留，作诊断验证工具）。
- 数据：不打包 `zhangju-full.qjm`、`dicts/general.qj`、`dicts/idioms.qj`、`vietnamese*.qj`、`codes/*.qj`、`assets/stroke` 许可、`assets/levels/*`（0.4.2-lite 统计删除后也去掉）；保留 `dict.qj`、`glossary-en.qj`、`glossary-zh.qj`、`english.qj`、`english-ipa.qj`、`schemes/wubi86.qj`、`assets/emoji/*`、`assets/sample/dict.tsv`。
- 安装：精简安装包覆盖安装到 `D:\Program Files\Qingjian`（沿用原 AppId 与卸载记录），当前版本 `0.4.3-lite`。
- 文档：放仓库新建 `doc/`（本文件、`DESIGN.md`、`PROJECT_STATE.md`、`CHANGELOG.md`、`TEST.md`、`DEPLOY.md`）；上游 `README.md`、`docs/` 不改。

## 2. 目录结构（精简后）

```
qingjian/
├─ Cargo.toml                # workspace members 缩减为 Windows 相关
├─ crates/
│  ├─ qingjian-core/         # 引擎（删除 voice、engine/prediction、engine/rescoring、engine/gloss 云实现）
│  ├─ qingjian-dictionary/   # 词库（保留）
│  ├─ qingjian-translate/    # 释义表（保留，候选译文）
│  ├─ qingjian-learning/     # 学习（保留）
│  ├─ qingjian-platform/     # 配置/协议（删 predict/model/clipboard 段）
│  ├─ qingjian-lm/           # 三元模型代码（保留，不随包数据）
│  ├─ qingjian-format/       # .qj 容器（保留）
│  ├─ qingjian-render/       # 候选窗渲染（保留）
│  ├─ qingjian-update/       # 更新检查（保留，默认关）
│  ├─ qingjian-code/         # 代码高亮片段（保留，输入法在用）
│  ├─ bamboo-slip/           # 自绘 UI 引擎（保留）
│  └─ bamboo-slip-i18n/      # 多语言文案（保留）
├─ apps/
│  ├─ cli/                   # 保留（移除 predict/neural 相关命令）
│  ├─ settings/              # 新版设置程序（删云服务/实验功能模型与剪贴板/词库下载）
│  └─ windows/{server,tsf,installer}/
├─ tools/
│  ├─ gloss-gen/             # 保留（数据生成，不依赖被删 crate）
│  ├─ release-sign/          # 保留（发版签名工具）
│  └─ release/               # 保留（发行脚本素材；build.ps1 不再调用取数脚本）
├─ doc/                      # 精简版文档
├─ assets/、data/            # 随包数据源与生成物（打包时按清单取）
└─ 删除：crates/{qingjian-predict,qingjian-voice,qingjian-neural,qingjian-clipboard,qingjian-clipboard-sync,qingjian-download}、apps/{clipboard,macos,linux,android}、apps/windows/settings、tools/dict-convert
```

## 3. 模块改动清单（以 v0.4.1 实际文件为准）

### 3.1 根 `Cargo.toml`

- `members` 保留：`crates/qingjian-core`、`qingjian-dictionary`、`qingjian-translate`、`qingjian-learning`、`qingjian-platform`、`qingjian-lm`、`qingjian-format`、`qingjian-render`、`qingjian-update`、`qingjian-code`、`bamboo-slip`、`bamboo-slip-i18n`、`apps/cli`、`apps/settings`、`apps/windows/server`、`apps/windows/tsf`、`tools/gloss-gen`、`tools/release-sign`。
- `workspace.dependencies` 移除：`qingjian-predict`、`qingjian-voice`、`qingjian-neural`、`qingjian-clipboard`、`qingjian-clipboard-sync`、`qingjian-download`。
- 视情况清理仅被删除模块使用的外部依赖（如 `async-openai` 等，按 `cargo` 编译/`cargo-udeps` 人工确认后删）。

### 3.2 `crates/qingjian-platform`

| 文件 | 改动 |
| --- | --- |
| `Cargo.toml` | 移除 `qingjian-predict` 依赖 |
| `src/config/mod.rs` | 移除 `use qingjian_predict::PredictConfig`、`pub predict: PredictConfig`、`pub model: LocalModelConfig`、`pub clipboard: ClipboardConfig` 及对应 `pub use`/`mod` 声明（`clipboard/`、`model/` 目录删除；`PredictConfig` 直接删除不迁移） |
| `src/config/shortcut.rs`（及模板生成处） | 删除 `predict`、`translate_selection`、`translate_panel` 字段与模板注释/默认值；保留 `translation`、`translation_second`（候选译词数字键） |
| `src/config/mod.rs` 的配置模板 | 删除 `[predict]`、`[model]`、`[clipboard]` 段；`[dictionaries]` 默认 `domains` 调整（去掉 general/idioms）；`[update] check` 在 0.4.1-lite 默认 `false`，**0.4.2-lite 改为 `true` 且更新源改读本仓库 GitHub Releases**；0.4.2-lite 另删除 `ui_language` 与 `double_shift_input` 模板键 |
| `src/protocol/server.rs` | `InputSettings` 删除 `predict` 字段及默认/测试；如其它协议类型含云/剪贴板/语音字段一并删；`PROTOCOL_VERSION` +1 |
| 配置兼容 | `Config` 为 `#[serde(default)]` 默认忽略未知字段：旧配置残留段不报错；模板测试同步修改 |

### 3.3 `crates/qingjian-core`

删除：
- `src/voice/`（`Transcriber`、`TranscriptEvent`、`NoTranscriber`）及 `lib.rs` 导出；
- `src/engine/prediction/`（`Predictor`、`Prediction`、策略、`CloudWord`、`NoPredictor`）；
- `src/engine/rescoring/`（`RescoreWorker`、`NEURAL_*` 常量）；
- `src/engine/gloss/` 云释义兜底（`GlossFiller`/`NoGlossFiller`/`FilledGloss`，保留本地译文的 `annotation/` 与 `translator.rs`）；
- `src/engine/voice.rs`；
- `InputSource::Cloud / CloudSentence / Voice`、`CandidateKind` 中仅属于云/语音/神经模型的变体（同步改 `qingjian-platform::protocol` 与 TSF）；
- 相应测试：`engine/tests/cloud/`、`panel_translate.rs`、`p2c_placement.rs`、rescoring 测试等。

保留并核对：
- `engine/query/`（`query_mixed`/`query_code`/`query_phonetic`）、`ranking/`、`learning/`、`choice/`（右键菜单置顶）、`engine/candidate_menu.rs`、`sentence/`（`NoLanguageModel` 路径）、`shortcut/clipboard.rs`（`v` 模式读系统剪贴板）、英文/emoji/annotation 等。

### 3.4 `apps/windows/server`

| 位置 | 改动 |
| --- | --- |
| `Cargo.toml` | 移除 `qingjian-predict`、`qingjian-neural` |
| `src/lib.rs` | 移除 `pub mod clipboard_process; pub mod speech;` |
| `src/main.rs` | 移除 `clipboard_process::sync(...)`、`dispatch::attach_cloud(...)`、`router.configure_local_model(...)`、`usage_path`（`qingjian_predict::API_USAGE_FILE`）；Ready 日志移除 `cloud=`、`model=`、`model_enabled=`；保留 `language_model: LanguageModelFiles::find(...)`（缺文件返回 None，Engine 用 `NoLanguageModel`） |
| 删除文件 | `src/clipboard_process.rs`、`src/speech.rs`、`src/dispatch/translate/`、`src/dispatch/composed/prediction.rs`、`src/dispatch/rescore/`、`src/dispatch/key/panel/translate.rs` |
| `src/dispatch/` | `mod.rs` 移除上述模块；`message.rs`/`config.rs`/`reload/`/`composed/` 中调用点清理；`clipboard_source.rs` 保留（v 模式 `cb` 用系统剪贴板） |
| `src/assembly/mod.rs` | 删除 `cleanup_legacy_zhiyi_ngram`（神经模型遗留）；保留三元模型加载（缺文件自动跳过） |
| 测试 | 删除云端/重打分/翻译相关测试（`tests/cloud_usage.rs`、`engine_loop/prediction.rs` 等） |

### 3.5 `apps/windows/tsf`

- 随 `InputSettings` 删除 `predict` 字段：`com/service/{composing_keys.rs,key_sink/mod.rs,mod.rs,mode.rs,processor.rs}` 中关于 `predict_combo` 的字段、比较、注册与清理逻辑全部移除；
- 其它协议/候选枚举变动同步处理，保证与 Server 同版本编译。

### 3.6 `apps/settings`（新版设置程序）

| 项 | 改动 |
| --- | --- |
| `Cargo.toml` | 移除 `qingjian-predict`、`qingjian-download`、`[dev-dependencies] qingjian-clipboard` |
| 页面 | 删除 `view/pages/cloud.rs`、`view/pages/experimental.rs`（模型下载与剪贴板设置；若含非云内容并入其它页） |
| `page_id.rs` / `settings/navigation.rs` | 移除 `PageId::Cloud`、`PageId::Experimental` 及侧栏项、默认页逻辑 |
| `settings/clipboard.rs` | 删除（剪贴板面板设置） |
| `settings/shortcuts.rs` 及相关字段 | 移除 `translate_selection`、`predict`、`translate_panel` 行 |
| `stats/cloud.rs` | 删除云端统计/词汇翻译部分；`stats/mod.rs` 去掉引用 |
| `jobs/cloud_test.rs`、`jobs/model_index/`、`jobs/dict_index/`、`jobs/download/` | 删除（云服务测试、模型下载、词库索引/下载） |
| `support/mod.rs` | 移除 `Feature::Clipboard`、`Feature::ExperimentalModels`、云服务/下载相关支持表项 |
| `view/pages/dictionaries.rs` | 保留词库列表/导入/禁用；删除下载入口 |
| `view/pages/vocabulary` | 保留本地生词本；移除依赖云翻译的展示逻辑（如有） |
| `jobs/update_check.rs` | 版本号 `0.4.1-lite` 视为开发/个人版：不自动提示更新（在 `is_dev_version` 或等价判断中兼容 `-lite` 后缀） |

### 3.7 `apps/cli`

- `Cargo.toml` 移除 `qingjian-predict`、`qingjian-neural`；
- 删除 `src/zhiyi.rs`、`src/eval/p2c.rs` 及 `args.rs`/`main.rs`/`eval/`/`cold/`/`replay/`/`display.rs` 中对预测/神经/云相关选项的引用；
- 保留：候选查询、逐键计时（Timings）、`--replay`、`--eval-text` 等核心验证命令。

### 3.8 非 Windows 平台与工具

- 删除目录：`apps/macos`、`apps/linux`、`apps/android`、`apps/clipboard`、`apps/windows/settings`、`tools/dict-convert`；
- 删除 crate 目录：`crates/qingjian-predict`、`crates/qingjian-voice`、`crates/qingjian-neural`、`crates/qingjian-clipboard`、`crates/qingjian-clipboard-sync`、`crates/qingjian-download`；
- 清理 `.github/workflows`（如需）、`deny.toml` 中对已删 crate 的引用；
- `tools/gloss-gen`、`tools/release-sign` 保留（不依赖被删 crate，按 v0.4.1 的 `Cargo.toml` 核对）。

## 4. 数据结构与存储

- **配置**（`%APPDATA%\Qingjian\config.toml`）：删除 `[predict]`、`[model]`、`[clipboard]` 段与 `[shortcut]` 的 `predict`/`translate_selection`/`translate_panel`；`[update] check` 默认 `false`；旧配置中残留键被 serde 忽略。
- **用户学习数据**（`%APPDATA%\Qingjian\learning\`）：格式不变（`user.tsv`、`user-ngram.tsv`、`user-choices.tsv`、`user-code-words.tsv` 等）。
- **随包数据**：按 DESIGN.md §5.2 清单；`data/generated` 保留在磁盘供构建，仅打包清单删减。
- **用户下载词库**：删除 `%LOCALAPPDATA%\Qingjian\downloads\dicts\domain-it-computing.qj`、`domain-places.qj`；`custom\dicts` 为空目录保持不动。
- **协议**：`InputSettings` 删 `predict`；`PROTOCOL_VERSION` 11 → 12（Server 与 DLL 同版本重编）。

## 5. 关键流程（改后）

### 5.1 启动装配（Windows Server）

读配置 → 写模板（缺省时）→ 装日志 → `bundled_root()` → 基础词库 `dict.qj` → 学习数据 → 译文 `glossary-en.qj` → 记录/生词本 → 附加词库（无 `general`/`idioms`，用户目录已清空）→ `reigns`/`chars` → 英文释义 `glossary-zh.qj` → `english.qj` → `english-ipa.qj` → emoji → 三元模型（文件缺失 → `None`，`NoLanguageModel`）→ 五笔方案 `wubi86.qj` → 按配置 `set_*` → 起 UI 与管道。

预期：启动日志不再出现 `general.qj`、`idioms.qj`、`vietnamese*`、`stroke`、三元语言模型与 onnx/云相关加载，工作集与启动耗时显著下降（实测记录）。

### 5.2 按键 → 候选（保持不变）

`query_mixed`：形码侧查 `wubi86.qj`、拼音侧查 `dict.qj`（不再查 127 万条附加词库），合并排序；学习层 `choice_weight`/transition 参与（无三元模型时走词频兜底）；译文/英文/emoji 按配置参与。保留 `Timings`（parse/lookup/rank）。

### 5.3 整句与学习

`LanguageModel` = `NoLanguageModel`：整句转换/选词重排不使用三元打分，采用词库统计与个人 n-gram/用户词频；自动造词、五笔组词、右键置顶逻辑不变。

## 6. 卡顿诊断实施方案

1. **基线（W0，改代码前）**：在 `v0.4.1` 代码上以 debug/临时插桩记录每次 `Engine::query` 的 `Timings` 与总耗时（debug 日志级别 `RUST_LOG=debug` 或临时 info 行），在 Trae CN / 记事本 / 浏览器 里各打 20 段（全拼、五笔、混输），记录 P50/P95；记录启动各阶段日志（`dictionary_ms`、各文件加载耗时）与工作集；
2. **CLI 对照**：`apps/cli` 以同一份 `config.toml` 词库做逐键计时，区分 Core 耗时与 IPC/外壳耗时；
3. **裁剪后复测**：同样场景重测，输出对比表写进 `doc/TEST.md`；
4. **结论**：若仍存在明显延迟，按实测定位（查询/排序/渲染/IPC/宿主），在 `doc/PROJECT_STATE.md` 记录现象/根因/处理；不靠删功能掩盖。

## 7. 错误处理与容错

- 缺模型文件：`LanguageModelFiles::find` 返回 `None` → 无三元模型启动，不报错。
- 缺随包数据：`main.rs` 各 `generated(...)` 返回 `None` 跳过；打包 `.iss`/`build.ps1` 仍校验保留文件齐全，缺则编译前报错。
- 旧配置兼容：serde 忽略未知字段；若 `config.toml` 有已删选项不会崩溃。保存配置时模板不再写出已删段；`toml_edit` 只更新已知项，旧段留待用户手动清（或首次保存时迁移清理，实施时视 `config.rs` 行为决定并记录）。
- 回滚：安装前完整备份安装目录与配置。

## 8. 日志

- 删除 Ready 日志中 `cloud`/`model`/`model_enabled` 字段；
- 删除云联想/语音/剪贴板/本地模型相关日志；
- 保留并新增（仅 debug 或临时）：按键查询耗时分项日志（诊断用，交付后保留 debug 级记录）；
- 日志文件路径与滚动策略不变（`%LOCALAPPDATA%\Qingjian\logs`，留 7 天）。

## 9. 环境搭建

1. Rust 1.100.0（MSVC）与 VS2022 BuildTools 已就绪；确认 `cargo --version` 为 1.100.0（`rust-toolchain.toml` 约束）。
2. 安装 Inno Setup（打包用）：
   - 下载官方安装包（jrsoftware.org，Inno Setup 7 或 6.4+；`build.ps1` 优先 7）；
   - 安装到默认目录（`C:\Program Files\Inno Setup 7` 或 `(x86)`）；若换路径用 `QINGJIAN_ISCC` 指定；
   - 校验 `ISCC.exe` 可执行。
3. 安装依赖走 crates.io 已有缓存/网络；本机 `target/` 目前不存在，首次 release 构建会拉取并编译（耗时较长属正常）。

## 10. 构建、打包与版本号

### 10.1 版本号

- `apps/windows/server/Cargo.toml`、`apps/windows/tsf/Cargo.toml`、`apps/settings/Cargo.toml` 三处 `version = "0.4.3-lite"`；
- 同步 `Cargo.lock`（先不带 `--locked` 跑 `cargo check --workspace --tests` 或 `cargo build` 自动更新）后再用 `--locked`；
- `apps/settings` 的「关于」页 `version_label()` 读取 `CARGO_PKG_VERSION` → 显示 `0.4.3-lite`；
- 安装包名 `qingjian-0.4.3-lite-windows-x86_64-setup.exe`，Inno `AppVersion=0.4.3-lite`、`VersionInfoVersion=0.4.3`（`build.ps1` 现有 `-replace '-.*$'` 逻辑得到 0.4.3）；
- TSF DLL 在安装包中命名为 `qingjian_tsf-0.4.3-lite.dll`（由 `AppVersion` 派生）。

### 10.2 `build.ps1` 改造

- 删除：`models-fetch.py`、`dicts-fetch.py` 调用；`settings-runtime` 暂存；`fetch-onnxruntime.ps1`；32 位构建；
- 保留但改为校验文件：`data\generated\dict.qj`、`glossary-en.qj`、`glossary-zh.qj`、`english.qj`、`english-ipa.qj`、`schemes\wubi86.qj`、`assets\emoji\*.tsv`、`assets\sample\dict.tsv`（数据裁剪后磁盘上已存在，不联网；`reigns.tsv`/`chars\*.tsv` 在 0.4.1 实装中不存在且 Server 不加载，已从清单去掉；0.4.2-lite 又移除了 `assets\levels\*.tsv` 校验并加入安装清理；`data\generated` 本机已从 `backup\Qingjian-0.4.1-installed` 复制所需文件）；
- 构建：`cargo build --release --locked -p qingjian-windows-server -p qingjian-windows-tsf -p qingjian-settings`；
- 产物检查列表：`release\qingjian_tsf.dll`、`release\qingjian-server.exe`、`release\qingjian-settings.exe`；
- `QINGJIAN_BUILD` 仍记录 git 短哈希 + 日期（便于对照）；`-Sign` 选项保留（本机安装不签名，`QINGJIAN_UIACCESS=0`）。

### 10.3 `qingjian.iss` 改造

- `[Files]` 删除：`i686...\qingjian_tsf.dll`（32 位）、`qingjian-clipboard.exe`、`qingjian-settings-legacy.exe`、`settings-runtime\*`、`onnxruntime.zip/dll` 与 onnxruntime 许可、`zhangju-full.qjm`、`dicts\idioms.qj`、`dicts\general.qj`、`vietnamese*.qj`、`codes\*.qj`、`assets\stroke\LICENSE-CNS11643.txt`；
- `[Files]` 保留：`qingjian_tsf.dll`（64 位）、`qingjian-settings.exe`、`qingjian.ico`、随包数据与资源（按 DESIGN.md §5.2）、`qingjian-server.exe`（保持放最后）；
- `[Icons]` 删除「青简旧版设置」；保留「青简设置」「卸载青简」「青简 Server」启动项；
- `[Run]` 删除 32 位 `regsvr32`；保留 `icacls` 与 64 位 `regsvr32`；
- `[UninstallRun]` 删除 32 位反注册与旧版设置 `taskkill`、剪贴板 `taskkill`；
- `[InstallDelete]` 新增（覆盖安装时清理旧版遗留，确保目录真正变小；实际实现）：
  - `{app}\qingjian-clipboard.exe`、`{app}\qingjian-settings-legacy.exe`、`{app}\onnxruntime.dll`、`{app}\licenses\onnxruntime*`、`{app}\qingjian_tsf-*-x86.dll`；
  - 旧 WinUI 设置运行时根目录文件 31 项（逐一列明，清单来源 `settings-runtime.txt` 的根目录 DLL/PRI：`coremessagingxp.dll`…`wuceffectsi.dll`）；
  - `{app}\data\generated\zhangju-full.qjm`、`{app}\data\generated\dicts`（整目录）、`{app}\data\generated\vietnamese.qj`、`{app}\data\generated\vietnamese-chinese.qj`、`{app}\data\generated\codes`（整目录）、`{app}\assets\stroke`（整目录）、`{app}\assets\levels`（0.4.2-lite 新增），以及旧版其他语种释义表/TSV；
  - 旧运行时各语言资源目录（约 90 个 `af-za` 之类子目录）由 `[Code]` 的 `DeleteLegacyRuntimeDirs` 在 `ssPostInstall` 删除 `{app}` 下除 `data`/`assets`/`licenses` 以外的目录；
  - 实际覆盖安装后 `D:\Program Files\Qingjian`：旧版 347.61MB / 235 文件 → 0.4.1-lite 92.74MB / 18 文件 → 0.4.2-lite 91.06MB / 16 文件 → 0.4.3-lite 91.05MB / 16 文件（含被占用、已登记重启删除的旧 `qingjian_tsf-0.4.2-lite.dll` 3.24MB；重启后约 87.81MB / 15 文件）；
- `[UninstallDelete]` 与 `[Code]`（`DeleteStaleDlls` 等）保留；`TsfDll` 宏跟随 `AppVersion` 自动处理旧版本 `qingjian_tsf-0.4.1.dll` 清理。

### 10.4 打包命令

```powershell
pwsh -File apps\windows\installer\build.ps1            # 编译 + 打安装包
pwsh -File apps\windows\installer\build.ps1 -SkipBuild # 仅重打安装包
```

产物：`target\installer\qingjian-0.4.3-lite-windows-x86_64-setup.exe`（25.40 MB / 26,635,452 字节；历史 0.4.2-lite 为 25.50 MB / 26,743,219 字节）。

## 11. 部署与回滚

- 备份：`D:\Program Files\Qingjian` → `E:\app\输入法\backup\Qingjian-0.4.1-installed\`；`%APPDATA%\Qingjian\config.toml` → 同备份目录；
- 删除：`%LOCALAPPDATA%\Qingjian\downloads\dicts\domain-it-computing.qj`、`domain-places.qj`；
- 配置修正：用户现有 `config.toml` 的 `[dictionaries] domains` 去掉 `general`/`idioms`；`[update] check` 在 0.4.2-lite 起设为 `true`（读本仓库 GitHub Releases；旧段如 `double_shift_input`/`ui_language` 可保留，程序忽略未知字段）；
- 安装：运行精简安装包（覆盖到 `D:\Program Files\Qingjian`）；按完成页提示注销/重启或重启相关应用；
- 验收：用户亲自打字确认；我提供日志耗时/工作集/目录体积的前后对比；
- 回滚：停 Server 后以备份覆盖原安装目录并重启；或重新运行官方 0.4.1 安装包。

## 12. 测试计划

| 编号 | 用例 | 预期 |
| --- | --- | --- |
| T1 | `cargo test` 保留 crate（core/platform/learning/dictionary/translate/lm/render/update/code 等） | 全部通过（删除功能相关测试后） |
| T2 | `cargo check` / `clippy` Windows 三件套 | 无错误；无残留未用导入 |
| T3 | 基线对比（W0）：启动耗时、工作集、按键 P50/P95 | 裁剪后启动更快、内存更低（给出实测数字） |
| T4 | 启动日志核对 | 无 `general.qj`、`idioms.qj`、`vietnamese`、`stroke`、`trigram`、onnx/云相关加载 |
| T5 | 全拼输入（词库、自定义短语） | 候选正常、短语命中 |
| T6 | 五笔输入 + 全拼/五笔混输 | 混输候选正常；纯拼音/纯五笔切换正常 |
| T7 | 学习与置顶 | 选词频率影响排序；右键置顶/取消置顶生效；自动造词/五笔组词生效 |
| T8 | 英文提示与译文 | 中文模式英文候选/补全出现；候选旁英文译文、glossary-zh 正常；emoji/颜文字/符号正常 |
| T9 | 设置程序 | 侧栏无云服务/实验功能/剪贴板入口；词库页无下载入口；快捷键无预测/翻译项；「关于」显示 `0.4.1-lite`；旧配置加载保存正常 |
| T10 | 已删功能无入口 | 菜单/托盘/快捷键中无云联想、划词翻译、剪贴板面板入口；`predict`/`translate_selection` 等快捷键无反应 |
| T11 | 安装包覆盖升级 | 安装到原目录成功；旧文件（模型、general、legacy、onnx、32 位 DLL）被清理；目录体积明显减小 |
| T12 | 用户验收 | 用户打开应用打字确认不卡、五项最终效果满足 |

## 13. 开发任务拆分与顺序

| 顺序 | 任务 | 产出 / 验证 |
| --- | --- | --- |
| W0 | 基线测量与诊断仪器（改代码前，可临时） | 基线数据与结论 |
| W1 | 切分支 `lite/0.4.1`（从 v0.4.1）；备份现有安装与配置 | 分支就绪、备份完成 |
| W2 | 删除 crate/app 目录与非 Windows 平台、`tools/dict-convert`；根 `Cargo.toml` 清理 | `cargo metadata` 可解析 |
| W3 | `qingjian-platform` 配置/协议清理 | `cargo check -p qingjian-platform` |
| W4 | `qingjian-core` 删除云/语音/神经/模型重打分相关代码与测试 | `cargo test -p qingjian-core` |
| W5 | `apps/windows/server`、`apps/windows/tsf` 清理 | `cargo check`/`test` Windows 两 crate |
| W6 | `apps/settings` 页面/任务清理与版本号处理 | `cargo check -p qingjian-settings` |
| W7 | `apps/cli` 清理；数据裁剪配置（模板默认值、`[dictionaries]`） | `cargo check -p qingjian-cli` |
| W8 | `build.ps1`、`qingjian.iss` 改造；三处 `0.4.1-lite`；安装 Inno Setup；构建安装包 | 安装包产物 |
| W9 | 安装覆盖、清理用户数据、实测对比 | 测试记录 `doc/TEST.md`、用户验收 |
| W10 | 文档收尾与提交 | 全套文档更新 + 中文提交 |
| W11 | 0.4.2-lite 追加：界面只留简体中文、删除越南语模式与 levels、删除统计页与 UsageStats 采集、更新改读 GitHub Releases、版本升 0.4.2-lite、推 `main` 并发布 Release | 测试通过、安装包与 GitHub Release 就绪 |
| W12 | 0.4.3-lite 修复：候选右键菜单点外部自动关闭；升版本、测试、打包、覆盖安装与文档同步 | 测试通过（1718 passed，3 TSF 布局环境失败）、安装包与覆盖安装完成，待确认后发布 |

> 关键节点确认：删除目录（W2）、改代码（W3–W7）、覆盖安装（W9）、提交（W10）前均向用户确认。

## 14. 风险与应对

| 风险 | 应对 |
| --- | --- |
| 删除 core 云/语音/神经接口波及面大，编译错误多 | 按 crate 自底向上（platform → core → server/tsf → settings/cli），每步 `cargo check`；先删调用再删模块 |
| 无三元模型导致整句输入质量下降 | 用户已确认不保留；混输仍可用；在验收时告知实际效果，必要时可恢复模型数据 |
| `0.4.2-lite` 等版本号与 Cargo.lock/`--locked` 冲突 | 更改版本后先 `cargo check`/`cargo build`（不加 `--locked`）生成 lock，再恢复 `--locked` |
| Inno Setup 未安装导致无法打包 | W8 前安装；`QINGJIAN_ISCC` 可指定任意位置 |
| 覆盖安装旧文件残留使目录未变小 | `[InstallDelete]` 显式清理（§10.3）并在测试 T11 验证 |
| 用户配置带 `[predict]` 等旧段 | serde 忽略未知段；`domains` 去两项；0.4.2-lite 起 `[update] check=true` 读本仓库 GitHub Releases；`-lite` 正常参与版本比较（仅 `dev` 前缀不检查更新） |
| 误删保留功能（译文/英文/emoji/置顶） | 删除前核对导入链；T5–T8 专项验收 |

## 15. 文档同步

- `README.md`：个人精简版主页（功能、下载、使用、构建、结构、文档导航）；
- `doc/UPGRADE.md`：后续升级手册（自己发版升级 checklist + 可选同步上游 + 回滚/排查 + Release 模板）；
- `doc/CHANGELOG.md`：`0.4.3-lite`、`0.4.2-lite` 与 `0.4.1-lite` 条目（新增/优化/修复/调整）；
- `doc/PROJECT_STATE.md`：当前版本、已完成、踩坑（现象/根因/修复/教训）、构建命令、已知限制；
- `doc/TEST.md`：测试用例与实际输出；
- `doc/DEPLOY.md`：构建、打包、安装、回滚、GitHub 发布步骤（含 Inno Setup 安装）；
- `doc/RELEASE_NOTES.md`：当前版本 Release 说明（发新版时重写）；
- `doc/DESIGN.md` / 本文件：如有决策、裁剪范围、打包/版本变更同步更新；上游 `docs/` 保留参考不逐篇同步。

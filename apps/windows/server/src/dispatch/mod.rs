//! 协议分派：把 DLL 发来的 [`ClientMessage`] 交给 Engine，产出回给 DLL 的 [`ServerMessage`]。
//! 消息分派在 `message`，会话在 `session`，组句展示状态在 `composed`，按键在 `key`，
//! 候选窗口输出在 `candidates`，状态条在 `status`，配置热加载在 `reload`，
//! 形码码表在 `code`，符号面板在 `panel`。

mod candidates;
pub mod clipboard_source;
mod composed;
mod config;
mod key;
mod key_hint;
mod message;
mod mode;
mod panel;
mod reload;
mod schemes;
mod session;
mod status;
mod trace;

use std::collections::HashMap;
use std::path::PathBuf;
use std::time::{Duration, Instant};

use qingjian_core::candidate::arrows::Focus;
use qingjian_core::{Engine, Grid};
use qingjian_platform::logs::CompositionTrace;
use qingjian_platform::protocol::{
    CaretEdit, ClientMessage, Frame, IndicatorState, InputSettings, ScreenRect, ServerMessage,
    SessionId,
};
use qingjian_platform::{LogLevel, SchemeSlot};
use qingjian_render::Mode;

pub use self::candidates::{
    CandidateMenu, CandidateMouse, CandidateSink, NoopSink, RenderSettings,
};
use self::composed::Composed;
pub use self::config::RouterConfig;
use self::key_hint::KeyHintState;
pub use self::key_hint::{KeyHintContent, KeyHintView};
use self::panel::PanelGrid;
pub use self::panel::{PanelCell, PanelFrame, PanelMouse};
use self::reload::ConfigReload;
pub use self::reload::DataDirs;
pub use self::schemes::find_bundled_schemes;
use self::session::SessionInfo;
pub use self::status::{IndicatorMenu, NoopStatusSink, StatusEvent, StatusSink, StatusView};

/// 学习数据落盘间隔（与 macOS 壳一致）；Server 没有定时器，借消息节拍看时间。
const LEARNING_FLUSH_INTERVAL: Duration = Duration::from_secs(60);

/// 同一时刻只有一个应用有键盘焦点，所以一个 Engine 持当前组句；焦点切到别的会话时先清掉上一个的残留。
pub struct Router {
    /// 输入内核，进程内唯一。
    engine: Engine,

    /// 每页候选数 / 排布 / 外观 / 翻页键等。
    config: RouterConfig,

    /// 活跃会话及各自的宿主应用。
    sessions: HashMap<SessionId, SessionInfo>,

    /// 当前持有组句的会话。
    focused: Option<SessionId>,

    /// 当前组句的展示状态；没在组句时为 `None`。
    composed: Option<Composed>,

    /// 鼠标点候选窗口上屏、还没交给 DLL 的文本（哪个会话的）：下一拍轮询或下一个键带走。
    clicked: Option<(SessionId, String)>,

    /// 这一键要 DLL 对文档做的成对符号编辑（#928），随这次 `KeyResult` 带走。
    pending_caret: Option<CaretEdit>,

    /// 删候选后的屏幕提示，随下一帧下发、下一次按键清。
    notice: Option<String>,

    /// 当前高亮候选在布局里的下标（跨页）。
    highlight: usize,

    /// 横排展开成矩阵时的视口；`None` 是单行。新一轮查询收回单行（与 macOS 壳的 `Session` 一致）。
    grid: Option<Grid>,

    /// 方向键归拼音行还是候选（`arrows::route`）。改拼音时每敲一键都重查，所以跨查询保留，缓冲清空才回到候选。
    focus: Focus,

    /// 这轮查询里动过高亮：动过就不再拿重排结果换掉候选；注音模式数字键动过之后才选词。
    navigated: bool,

    /// 上次把学习数据落盘的时间。
    last_flush: Instant,

    /// 配置热加载状态；`None` 表示不热加载。
    reload: Option<ConfigReload>,

    /// 候选窗口输出端；Windows 上由 [`crate::ui`] 注入。
    candidates: Box<dyn CandidateSink>,

    /// 悬浮状态条输出端；Windows 上由 [`crate::ui`] 注入。
    status: Box<dyn StatusSink>,

    /// 当前中英模式（`true` 英文）；按应用记忆时是 `mode_session` 对应的那份。
    english: bool,

    /// 最近同步中英状态的会话，与持有组句的 `focused` 分开，切模式不抢走待上屏的组句。
    mode_session: Option<SessionId>,

    /// 应用 exe 名（小写）到中英状态；会话断开仍保留，Server 重启后清空。
    app_modes: HashMap<String, bool>,

    /// 当前输入法是不是青简：有 DLL 来取模式就是，切成别的输入法或前台切到无青简窗口后收起。状态条只在这时显示。
    ime_active: bool,

    /// 来自前台青简 DLL 的活跃消息单调序号（`SyncMode` / `ModeChanged` / `Key` / `Poll` / `Selection`）；
    /// 与 UI 线程共享，用来在切窗宽限期后无竞态地确认新前台是否还在用青简。
    ime_activity_seq: u64,

    /// 聚焦会话最近报来的光标矩形。
    last_rect: Option<ScreenRect>,

    /// 上次真正显示的帧与位置：没变就不重画（组字期间的空转 Poll 很多）。
    last_shown: Option<(Frame, Mode, ScreenRect, Option<KeyHintView>)>,

    /// 符号面板当前分类的格子；面板没开时为 `None`。
    panel: Option<PanelGrid>,

    /// 上次显示的面板与光标矩形，没变就不重画；面板没在显示时为 `None`。
    last_panel: Option<(PanelFrame, Option<ScreenRect>)>,

    /// 随包的方案目录（启动时找好的，见 [`schemes::find_bundled_schemes`]）；没有为 `None`。
    bundled_schemes: Option<PathBuf>,

    /// 装着的形码方案（名字给状态条与主题显示），配置没动它时不重读码表。
    scheme_slot: SchemeSlot,

    /// 键位提示「卡住时显示」的进行态。
    key_hint: KeyHintState,

    /// 正在进行的这段组句的按键账；没在组句为 `None`。
    trace: Option<CompositionTrace>,
}

impl Router {
    pub fn new(mut engine: Engine, config: RouterConfig) -> Self {
        let english = config.english_mode && config.default_english;
        engine.set_pair_punctuation(config.pair_punctuation, config.english_pair_punctuation);
        Self {
            engine,
            config: RouterConfig {
                page_size: config.page_size.max(1),
                ..config
            },
            sessions: HashMap::new(),
            focused: None,
            composed: None,
            clicked: None,
            pending_caret: None,
            notice: None,
            highlight: 0,
            grid: None,
            focus: Focus::default(),
            navigated: false,
            last_flush: Instant::now(),
            reload: None,
            candidates: Box::new(NoopSink),
            status: Box::new(NoopStatusSink),
            english,
            mode_session: None,
            app_modes: HashMap::new(),
            ime_active: false,
            ime_activity_seq: 0,
            last_rect: None,
            last_shown: None,
            panel: None,
            last_panel: None,
            trace: None,
            bundled_schemes: None,
            scheme_slot: SchemeSlot::default(),
            key_hint: KeyHintState::default(),
        }
    }

    /// 下发给 DLL 的按键行为设置：`OpenSession` 的回包带一次，之后每拍 `SyncMode` 也跟着走，
    /// 所以 DLL 不用自己读配置文件，配置改了也不用重开会话。英文候选按这个会话的应用算。
    pub(super) fn input_settings(&self, session: SessionId) -> InputSettings {
        let app = self
            .sessions
            .get(&session)
            .and_then(|info| info.app.as_deref());
        InputSettings {
            toggle_punctuation: self.config.toggle_punctuation,
            switch_mode: self.config.switch_mode,
            english_mode: self.config.english_mode,
            shift_letter_compose: self.config.shift_letter_compose,
            restore_mode: self.config.default_english || self.config.remember_mode_per_app,
            toggle_traditional: self.config.toggle_traditional,
            english_candidates: self.config.english_candidates_in(app),
            pronounce: self.config.pronounce,
            show_english_pronunciation: self.config.show_english_pronunciation,
            single_chars: self.config.single_chars,
            next_word: self.config.next_word,
            syllable_jump: self.config.syllable_jump,
            // 系统界面宿主里那扇 TSF 进程内候选窗由 DLL 自己画，字号 / 字重 / 动画只能由 Server 告诉它。
            candidate_font_size: self.config.font_sizes.0,
            annotation_font_size: self.config.font_sizes.1,
            candidate_weight: self.config.candidate_weight,
            reverse_above: self.config.reverse_above,
            tsf_log: self.config.log_level == LogLevel::Debug,
            zhuyin: self.config.zhuyin,
        }
    }

    /// 任务栏图标右键菜单打勾用的开关状态，随 `ModeSync` 每一拍下发。
    pub(super) fn indicator_state(&self) -> IndicatorState {
        IndicatorState {
            full_width_punctuation: self.config.full_width,
            english_full_width_punctuation: self.config.english_full_width,
            status_bar: self.config.status_enabled,
            update_available: self.update_available(),
            symbol_panel: self.panel_open(),
        }
    }

    pub fn set_candidate_sink(&mut self, sink: Box<dyn CandidateSink>) {
        sink.configure(self.config.render_settings());
        self.candidates = sink;
    }

    /// 直接碰 Engine：测试里改模式键这类启动时才设的开关。
    pub fn engine_mut(&mut self) -> &mut Engine {
        &mut self.engine
    }

    pub fn set_status_sink(&mut self, sink: Box<dyn StatusSink>) {
        self.status = sink;
    }

    /// 处理一条消息；`None` 表示不用回话。到点顺带把学习数据落盘。
    pub fn handle(&mut self, message: ClientMessage) -> Option<ServerMessage> {
        let response = self.traced(message);
        if self.last_flush.elapsed() >= LEARNING_FLUSH_INTERVAL {
            self.flush_learning();
        }
        response
    }

    pub fn flush_learning(&mut self) {
        self.engine.flush_learning();
        self.last_flush = Instant::now();
    }

    /// 工人循环的定时节拍：查配置热加载，键位提示停顿到点就重画一帧。
    pub fn tick(&mut self) {
        self.poll_config_reload();
        if self.engine.composition().is_empty() {
            return;
        }
        if self.key_hint.hesitated() {
            let shown = self.self_drawn_frame();
            self.reconcile_candidates(&shown);
        }
    }

    /// 下一次 `tick` 该在多久之后：看配置热加载的一秒，或键位提示停顿到点，取更近的。
    pub fn next_tick(&self) -> Duration {
        let mut next = reload::CONFIG_POLL_INTERVAL;
        if let Some(deadline) = self.key_hint.next_deadline() {
            next = next.min(deadline);
        }
        next
    }
}

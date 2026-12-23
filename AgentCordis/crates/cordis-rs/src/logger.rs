//! Framework logger facades, structured records and lifecycle-owned exporters.
//! Formatting/color rules adapted from Cordis (Shigma, MIT); see THIRD_PARTY_NOTICES.md.
use crate::{Context, EffectHandle, GenerationClosed, OperationContext, Service};
use std::{
    cell::RefCell,
    collections::{BTreeMap, VecDeque},
    sync::{
        Arc, Mutex, Weak,
        atomic::{AtomicU64, Ordering},
    },
};

thread_local! { static EXPORT_PATH: RefCell<Vec<usize>> = const { RefCell::new(Vec::new()) }; }
struct ExportGuard;
impl Drop for ExportGuard {
    fn drop(&mut self) {
        EXPORT_PATH.with(|path| {
            path.borrow_mut().pop();
        });
    }
}

/// Cordis exporter thresholds: larger values include more categories.
/// 按 OTel 严重度从高到低排为 Error、Warn、Info、Debug，默认阈值 Info 包含 Warn。
/// 越详细的级别值越大，与 `severity_number` 方向相反；按严重度比较请用 `severity_number()`。
#[derive(Clone, Copy, Debug, Default, Eq, Ord, PartialEq, PartialOrd)]
#[repr(u8)]
pub enum LoggerLevel {
    /// 无法完成当前操作的错误。
    Error = 0,
    /// 值得关注但可继续执行的异常。
    Warn = 1,
    /// 正常运行中的重要事件。
    #[default]
    Info = 2,
    /// 用于排查细节的调试记录。
    Debug = 3,
}

impl LoggerLevel {
    /// OTel 日志数据模型的 SeverityNumber：取各级别区间的第一个值。
    pub fn severity_number(self) -> u8 {
        match self {
            Self::Error => 17,
            Self::Warn => 13,
            Self::Info => 9,
            Self::Debug => 5,
        }
    }

    /// OTel 日志数据模型的 SeverityText。
    pub fn severity_text(self) -> &'static str {
        match self {
            Self::Error => "ERROR",
            Self::Warn => "WARN",
            Self::Info => "INFO",
            Self::Debug => "DEBUG",
        }
    }
}

/// 传给日志格式化器的结构化参数。
#[derive(Clone, Debug, PartialEq)]
pub enum LogValue {
    /// 文本参数。
    Text(String),
    /// 整数参数。
    Integer(i64),
    /// 浮点数参数。
    Number(f64),
    /// 布尔参数。
    Bool(bool),
    /// 结构化 JSON 参数。
    Json(String),
    /// 错误信息参数。
    Error(String),
    /// 显式空值。
    Null,
    /// 没有提供的值。
    Undefined,
}
impl From<&str> for LogValue {
    fn from(value: &str) -> Self {
        Self::Text(value.into())
    }
}
impl From<String> for LogValue {
    fn from(value: String) -> Self {
        Self::Text(value)
    }
}
impl From<i64> for LogValue {
    fn from(value: i64) -> Self {
        Self::Integer(value)
    }
}
impl From<i32> for LogValue {
    fn from(value: i32) -> Self {
        Self::Integer(value.into())
    }
}
impl From<f64> for LogValue {
    fn from(value: f64) -> Self {
        Self::Number(value)
    }
}
impl From<bool> for LogValue {
    fn from(value: bool) -> Self {
        Self::Bool(value)
    }
}

/// 由日志服务产生，只读。
#[derive(Clone, Debug)]
#[non_exhaustive]
pub struct LogRecord {
    /// 日志记录的顺序编号。
    pub sequence: u64,
    /// Unix 纪元起的纳秒，取自 Runtime 的时钟；宿主安装时钟时与宿主建的操作同一时间基。
    pub time_unix_nano: u64,
    /// 产生日志的日志器名称。
    pub name: Arc<str>,
    /// 记录的严重程度。
    pub level: LoggerLevel,
    /// 传给格式化器的原始参数。
    pub args: Arc<[LogValue]>,
    /// Identity only: log buffers must not retain a Fiber or its Runtime.
    pub fiber_id: Option<crate::FiberId>,
    /// 写日志的 Logger 所取自的 Context 上的当前操作。
    pub operation: Option<OperationContext>,
    /// 命名属性，对应 OTel 日志数据模型的 Attributes；按写入顺序，同名不合并。
    pub attributes: Arc<[(Arc<str>, LogValue)]>,
}

/// 将日志值转换为显示文本的回调。
pub type LogFormatter = dyn Fn(&LogValue, &LogRecord) -> String + Send + Sync;
type Export = dyn Fn(&LogRecord) + Send + Sync;

/// 单个日志导出器的格式和筛选选项。
#[derive(Clone)]
pub struct LogExporterOptions {
    /// 输出可用的颜色数量。
    pub colors: u8,
    /// 格式化输出的长度上限。
    pub max_length: usize,
    /// 按日志器名称设置的级别阈值。
    pub levels: BTreeMap<String, LoggerLevel>,
    /// 自定义日志格式转换器。
    pub formatters: BTreeMap<char, Arc<LogFormatter>>,
}
impl Default for LogExporterOptions {
    fn default() -> Self {
        Self {
            colors: 0,
            max_length: 10240,
            levels: BTreeMap::new(),
            formatters: BTreeMap::new(),
        }
    }
}

/// 创建日志器时使用的名称和级别。
#[derive(Clone, Debug, Default)]
pub struct LoggerConfig {
    /// 日志器使用的分类名。
    pub name: Option<Arc<str>>,
    /// 允许输出的日志级别。
    pub level: Option<LoggerLevel>,
}

struct Exporter {
    options: LogExporterOptions,
    export: Arc<Export>,
    readers: Arc<crate::service::PublicationReaders>,
    owner: Option<(Weak<crate::effect::Generation>, crate::FiberId)>,
}
struct Buffer {
    capacity: usize,
    records: VecDeque<Arc<LogRecord>>,
}
pub(crate) struct LoggerState {
    sequence: AtomicU64,
    next_exporter: AtomicU64,
    exporters: Mutex<BTreeMap<u64, Arc<Exporter>>>,
    buffer: Mutex<Buffer>,
    failed_exports: AtomicU64,
    clock: Arc<crate::operation_sink::RuntimeClock>,
}
impl LoggerState {
    fn new(clock: Arc<crate::operation_sink::RuntimeClock>) -> Arc<Self> {
        Arc::new(Self {
            clock,
            sequence: AtomicU64::new(0),
            next_exporter: AtomicU64::new(1),
            exporters: Mutex::new(BTreeMap::new()),
            buffer: Mutex::new(Buffer {
                capacity: 1000,
                records: VecDeque::new(),
            }),
            failed_exports: AtomicU64::new(0),
        })
    }
}

/// 提供具名日志器并管理缓冲和导出的服务。
#[derive(Clone)]
pub struct LoggerService {
    context: Option<Context>,
    state: Arc<LoggerState>,
}
impl Service for LoggerService {
    const NAME: &'static str = "logger";
}

impl crate::InterceptedService for LoggerService {
    type Config = LoggerConfig;
    type Intercept = LoggerConfig;
    fn merge(config: &mut LoggerConfig, layer: &LoggerConfig) {
        if layer.name.is_some() {
            config.name = layer.name.clone();
        }
        if layer.level.is_some() {
            config.level = layer.level;
        }
    }
}

impl Context {
    /// 本 Context 可见的日志服务，绑定到本 Context。
    ///
    /// # Panics
    /// 运行时的内建日志服务缺失时会触发 panic。
    pub fn logger_service(&self) -> LoggerService {
        let service = {
            let catalog = self.inner.catalog();
            // 日志服务按 Realm 隔离时该 Realm 可能没有提供方，回到根位置上的内建服务。
            catalog
                .services
                .peek::<LoggerService>(self.service_view.key::<LoggerService>(), true)
                .or_else(|_| {
                    let root =
                        crate::service::ServiceView::root(self.inner.id).key::<LoggerService>();
                    catalog.services.peek::<LoggerService>(root, true)
                })
                .expect("runtime publishes the builtin logger")
        };
        LoggerService {
            context: Some(self.clone()),
            state: service.state.clone(),
        }
    }
    /// 取得归属当前插件的默认日志器。
    pub fn logger(&self) -> Logger {
        self.logger_service().resolve(None)
    }
    /// 创建指定名称的日志器，保留当前身份和操作。
    pub fn named_logger(&self, name: impl Into<Arc<str>>) -> Logger {
        self.logger_service().resolve(Some(name.into()))
    }
}

impl LoggerService {
    pub(crate) fn builtin(clock: Arc<crate::operation_sink::RuntimeClock>) -> Self {
        Self {
            context: None,
            state: LoggerState::new(clock),
        }
    }
    fn resolve(&self, name: Option<Arc<str>>) -> Logger {
        self.resolve_for(self.context.as_ref(), name)
    }
    fn resolve_for(&self, context: Option<&Context>, name: Option<Arc<str>>) -> Logger {
        let mut config = LoggerConfig::default();
        for layer in context
            .map(|context| context.intercepts::<Self, LoggerConfig>())
            .unwrap_or_default()
        {
            <Self as crate::InterceptedService>::merge(&mut config, &layer);
        }
        let fiber = context.and_then(Context::fiber);
        let default_name = fiber.as_ref().map_or_else(
            || String::from("root"),
            |fiber| hyphenate(&fiber.state().plugin_name),
        );
        Logger {
            state: self.state.clone(),
            name: name.or(config.name).unwrap_or_else(|| default_name.into()),
            level: config.level,
            fiber_id: fiber.map(|fiber| fiber.id()),
            operation: context.and_then(|context| context.current_operation().cloned()),
        }
    }

    /// 获取给定名称的日志器。
    pub fn named(&self, name: impl Into<Arc<str>>) -> Logger {
        self.resolve(Some(name.into()))
    }
    /// 读取当前保留的日志记录快照。
    ///
    /// # Panics
    /// 前一次持锁操作发生 panic 导致内部锁中毒时会触发 panic。
    pub fn buffer(&self) -> Vec<Arc<LogRecord>> {
        self.state
            .buffer
            .lock()
            .expect("log buffer")
            .records
            .iter()
            .cloned()
            .collect()
    }
    /// 调整缓冲容量并裁掉超限的旧记录。
    ///
    /// # Panics
    /// 前一次持锁操作发生 panic 导致内部锁中毒时会触发 panic。
    pub fn set_buffer_size(&self, capacity: usize) {
        let mut buffer = self.state.buffer.lock().expect("log buffer");
        buffer.capacity = capacity;
        while buffer.records.len() > capacity {
            buffer.records.pop_front();
        }
    }
    /// 读取导出回调失败的累计次数。
    pub fn failed_exports(&self) -> u64 {
        self.state.failed_exports.load(Ordering::Relaxed)
    }
    /// 注册同步导出回调。丢弃句柄后回调仍保留，直到显式退订或日志状态释放。
    /// 临时订阅使用 [`Self::scoped_exporter`]。
    #[must_use]
    pub fn exporter<F>(&self, options: LogExporterOptions, export: F) -> LogSubscription
    where
        F: Fn(&LogRecord) + Send + Sync + 'static,
    {
        self.exporter_owned(options, Arc::new(export), None)
    }

    /// Keep the returned guard for the desired lifetime of a temporary host exporter.
    /// Plugins should use [`crate::PluginRunContext::log_exporter`] for generation cleanup.
    pub fn scoped_exporter<F>(
        &self,
        options: LogExporterOptions,
        export: F,
    ) -> ScopedLogSubscription
    where
        F: Fn(&LogRecord) + Send + Sync + 'static,
    {
        ScopedLogSubscription(self.exporter(options, export))
    }

    fn exporter_owned(
        &self,
        options: LogExporterOptions,
        export: Arc<Export>,
        owner: Option<(Weak<crate::effect::Generation>, crate::FiberId)>,
    ) -> LogSubscription {
        let state = &self.state;
        let readers = Arc::new(crate::service::PublicationReaders::default());
        let id = state
            .next_exporter
            .try_update(Ordering::Relaxed, Ordering::Relaxed, |id| id.checked_add(1))
            .expect("exporter identity exhausted");
        state.exporters.lock().expect("log exporters").insert(
            id,
            Arc::new(Exporter {
                options,
                export,
                readers: readers.clone(),
                owner,
            }),
        );
        LogSubscription {
            state: Arc::downgrade(state),
            id,
            readers,
        }
    }
}

impl crate::InvocableService for LoggerService {
    type Args = Option<Arc<str>>;
    type Output = Logger;
    async fn invoke(&self, caller: Context, name: Self::Args) -> Logger {
        self.resolve_for(Some(&caller), name)
    }
}

/// 手动管理的日志订阅。丢弃句柄后回调仍保留，请显式调用 [`Self::unsubscribe`]。
pub struct LogSubscription {
    state: Weak<LoggerState>,
    id: u64,
    readers: Arc<crate::service::PublicationReaders>,
}
impl LogSubscription {
    /// 移除本次注册。已经获准执行的回调可以完成，仅进入快照的回调不能再开始。
    ///
    /// # Panics
    /// 前一次持锁操作发生 panic 导致内部锁中毒时会触发 panic。
    pub fn unsubscribe(&self) -> bool {
        self.readers.close();
        let removed = self.state.upgrade().and_then(|state| {
            state
                .exporters
                .lock()
                .expect("log exporters")
                .remove(&self.id)
        });
        removed.is_some()
    }
}

/// Revokes new admissions on drop. Already admitted callbacks can finish.
#[must_use = "keep the guard alive until the exporter should be removed"]
pub struct ScopedLogSubscription(LogSubscription);

impl ScopedLogSubscription {
    /// Revoke early without waiting. Returns true only for the first removal.
    pub fn unsubscribe(&self) -> bool {
        self.0.unsubscribe()
    }
}

impl Drop for ScopedLogSubscription {
    fn drop(&mut self) {
        // Removing the last callback can run user destructors during unwinding.
        let _ = crate::panic_boundary::run(|| self.unsubscribe());
    }
}

/// 保留名称和归属信息的日志写入入口。
#[derive(Clone)]
pub struct Logger {
    state: Arc<LoggerState>,
    /// 读取日志分类名。
    pub name: Arc<str>,
    /// 读取日志器的级别配置。
    pub level: Option<LoggerLevel>,
    fiber_id: Option<crate::FiberId>,
    operation: Option<OperationContext>,
}

impl Logger {
    /// 取得 Logger 的插件运行；日志记录按它归属，插件不能改写。
    pub fn fiber_id(&self) -> Option<crate::FiberId> {
        self.fiber_id
    }
    /// 取得 Logger 的 Context 上的当前操作；Context 的当前操作不可变，取得时即确定，插件不能改写。
    pub fn operation(&self) -> Option<&OperationContext> {
        self.operation.as_ref()
    }
    /// 名字、级别与归属不变，当前操作换成 `context` 上的当前操作（没有则清空）。
    /// 服务回调与事件监听里，用自己的 Logger 写日志并归入收到的 Context 所在的操作。
    pub fn with_operation_of(&self, context: &crate::Context) -> Self {
        Self {
            operation: context.current_operation().cloned(),
            ..self.clone()
        }
    }

    /// 写入错误记录。
    pub fn error(&self, value: impl Into<LogValue>) {
        self.log(LoggerLevel::Error, value, []);
    }
    /// 写入信息记录。
    pub fn info(&self, value: impl Into<LogValue>) {
        self.log(LoggerLevel::Info, value, []);
    }
    /// 写入警告记录。
    pub fn warn(&self, value: impl Into<LogValue>) {
        self.log(LoggerLevel::Warn, value, []);
    }
    /// 写入调试记录。
    pub fn debug(&self, value: impl Into<LogValue>) {
        self.log(LoggerLevel::Debug, value, []);
    }

    /// 按指定级别写入一条记录。
    pub fn log(
        &self,
        level: LoggerLevel,
        value: impl Into<LogValue>,
        args: impl IntoIterator<Item = LogValue>,
    ) {
        self.emit(
            level,
            std::iter::once(value.into()).chain(args).collect(),
            Arc::from([]),
        );
    }

    /// 带命名属性写一条日志，属性随记录交给导出器。格式化输出只用消息与参数。
    pub fn log_with_attributes<K: Into<Arc<str>>>(
        &self,
        level: LoggerLevel,
        value: impl Into<LogValue>,
        attributes: impl IntoIterator<Item = (K, LogValue)>,
    ) {
        self.emit(
            level,
            Arc::from([value.into()]),
            attributes
                .into_iter()
                .map(|(key, value)| (key.into(), value))
                .collect(),
        );
    }

    fn emit(
        &self,
        level: LoggerLevel,
        args: Arc<[LogValue]>,
        attributes: Arc<[(Arc<str>, LogValue)]>,
    ) {
        let identity = Arc::as_ptr(&self.state) as usize;
        if EXPORT_PATH.with(|path| path.borrow().contains(&identity)) {
            return;
        }
        EXPORT_PATH.with(|path| path.borrow_mut().push(identity));
        let _guard = ExportGuard;
        let sequence = self
            .state
            .sequence
            .try_update(Ordering::Relaxed, Ordering::Relaxed, |value| {
                value.checked_add(1)
            })
            .expect("log sequence exhausted")
            + 1;
        let record = Arc::new(LogRecord {
            sequence,
            time_unix_nano: self.state.clock.now(),
            name: self.name.clone(),
            level,
            args,
            fiber_id: self.fiber_id,
            operation: self.operation.clone(),
            attributes,
        });
        if level <= self.level.unwrap_or_default() {
            let mut buffer = self.state.buffer.lock().expect("log buffer");
            if buffer.capacity > 0 {
                buffer.records.push_back(record.clone());
                while buffer.records.len() > buffer.capacity {
                    buffer.records.pop_front();
                }
            }
        }
        let exporters: Vec<_> = self
            .state
            .exporters
            .lock()
            .expect("log exporters")
            .values()
            .cloned()
            .collect();
        for exporter in exporters {
            let target = exporter
                .options
                .levels
                .get(&*self.name)
                .or_else(|| exporter.options.levels.get("default"))
                .copied()
                .or(self.level)
                .unwrap_or_default();
            if level > target {
                continue;
            }
            let admitted = match &exporter.owner {
                Some((generation, _)) => generation
                    .upgrade()
                    .and_then(|generation| generation.with_open(|| exporter.readers.pin()).ok())
                    .and_then(Result::ok),
                None => exporter.readers.pin().ok(),
            };
            let Some(pin) = admitted else {
                continue;
            };
            if crate::panic_boundary::run(|| {
                pin.invoke(|| match &exporter.owner {
                    Some((_, owner)) => {
                        crate::lifecycle::in_fiber_sync(*owner, || (exporter.export)(&record))
                    }
                    None => (exporter.export)(&record),
                })
            })
            .is_err()
            {
                self.state.failed_exports.fetch_add(1, Ordering::Relaxed);
            }
        }
    }

    /// 按导出选项将日志参数格式化为文本。
    pub fn format(options: &LogExporterOptions, record: &LogRecord) -> String {
        let Some((first, rest)) = record.args.split_first() else {
            return String::new();
        };
        let (initial, mut args) = match first {
            LogValue::Text(value) => (value.clone(), rest.iter()),
            LogValue::Error(_) => (String::from("%s"), record.args.iter()),
            _ => (String::from("%o"), record.args.iter()),
        };
        let mut chars = initial.chars().peekable();
        let mut output = String::new();
        while let Some(character) = chars.next() {
            if character != '%' {
                output.push(character);
                continue;
            }
            let Some(&code) = chars.peek() else {
                output.push('%');
                break;
            };
            if code == '%' {
                output.push('%');
                chars.next();
                continue;
            }
            if !options.formatters.contains_key(&code) && !"sdifoOcC".contains(code) {
                output.push('%');
                continue;
            }
            chars.next();
            let value = args.next().unwrap_or(&LogValue::Undefined);
            let formatted = if let Some(formatter) = options.formatters.get(&code) {
                formatter(value, record)
            } else {
                match code {
                    's' => string(value),
                    'd' | 'i' => number(value).trunc().to_string(),
                    'f' => number(value).to_string(),
                    'o' | 'O' => json(value),
                    'c' => String::new(),
                    'C' => Self::color(
                        options.colors,
                        Self::code(&record.name, options.colors).unwrap_or(0),
                        &string(value),
                        "",
                    ),
                    _ => unreachable!(),
                }
            };
            output.push_str(&formatted);
        }
        for value in args {
            output.push(' ');
            if let Some(formatter) = options
                .formatters
                .get(&'o')
                .filter(|_| matches!(value, LogValue::Json(_)))
            {
                output.push_str(&formatter(value, record));
            } else {
                output.push_str(&string(value));
            }
        }
        output
            .replace("\r\n", "\n")
            .split('\n')
            .map(|line| {
                let mut truncated: String = line.chars().take(options.max_length).collect();
                if line.chars().count() > options.max_length {
                    truncated.push_str("...");
                }
                truncated
            })
            .collect::<Vec<_>>()
            .join("\n")
    }

    /// 根据分类名和颜色数量确定颜色编号。
    pub fn code(name: &str, colors: u8) -> Option<u8> {
        const C16: &[u8] = &[6, 2, 3, 4, 5, 1];
        const C256: &[u8] = &[
            20, 21, 26, 27, 32, 33, 38, 39, 40, 41, 42, 43, 44, 45, 56, 57, 62, 63, 68, 69, 74, 75,
            76, 77, 78, 79, 80, 81, 92, 93, 98, 99, 112, 113, 129, 134, 135, 148, 149, 160, 161,
            162, 163, 164, 165, 166, 167, 168, 169, 170, 171, 172, 173, 178, 179, 184, 185, 196,
            197, 198, 199, 200, 201, 202, 203, 204, 205, 206, 207, 208, 209, 214, 215, 220, 221,
        ];
        if colors == 0 {
            return None;
        }
        let hash = name.encode_utf16().fold(0_i32, |hash, value| {
            hash.wrapping_mul(7)
                .wrapping_add(i32::from(value))
                .wrapping_add(13)
        });
        let palette = if colors >= 2 { C256 } else { C16 };
        Some(palette[hash.unsigned_abs() as usize % palette.len()])
    }
    /// 按颜色编号和装饰选项渲染文本，禁用颜色时返回原文。
    pub fn color(colors: u8, code: u8, value: &str, decoration: &str) -> String {
        if colors == 0 {
            return value.into();
        }
        let code = if code < 8 {
            code.to_string()
        } else {
            format!("8;5;{code}")
        };
        format!(
            "\u{1b}[3{code}{}m{value}\u{1b}[0m",
            if colors >= 2 { decoration } else { "" }
        )
    }
}

impl crate::PluginRunContext {
    /// 注册随本代结束而移除的日志导出器。
    ///
    /// # Panics
    /// 前一次持锁操作发生 panic 导致内部锁中毒时会触发 panic。
    pub fn log_exporter<F>(
        &self,
        options: LogExporterOptions,
        export: F,
    ) -> Result<EffectHandle, GenerationClosed>
    where
        F: Fn(&LogRecord) + Send + Sync + 'static,
    {
        let holder = Arc::new(Mutex::new(None::<LogSubscription>));
        let cleanup = holder.clone();
        let resources = Arc::downgrade(&self.resources);
        let effect = self.generation.register_with(
            "logger exporter",
            Box::new(move || {
                Box::pin(async move {
                    let subscription = cleanup.lock().expect("exporter registration").take();
                    if let Some(subscription) = subscription {
                        subscription.unsubscribe();
                        if let Some(resources) = resources.upgrade() {
                            resources
                                .lock()
                                .expect("generation resources")
                                .exporters
                                .retain(|readers| !Arc::ptr_eq(readers, &subscription.readers));
                        }
                        subscription.readers.drain_leases(None).await;
                    }
                    Ok(())
                })
            }),
            || {
                let subscription = self.logger_service().exporter_owned(
                    options,
                    Arc::new(export),
                    Some((
                        Arc::downgrade(&self.generation),
                        self.fiber().expect("plugin owner").id(),
                    )),
                );
                self.resources
                    .lock()
                    .expect("generation resources")
                    .exporters
                    .push(subscription.readers.clone());
                *holder.lock().expect("exporter registration") = Some(subscription);
                Ok::<_, std::convert::Infallible>(())
            },
        );
        match effect {
            Ok(((), effect)) => Ok(effect),
            Err(crate::effect::RegistrationError::Closed(error)) => Err(error),
            Err(crate::effect::RegistrationError::Publish(error)) => match error {},
        }
    }
}

fn hyphenate(value: &str) -> String {
    let mut result = String::new();
    for character in value.chars() {
        if character.is_uppercase() && !result.is_empty() {
            result.push('-');
        }
        result.extend(character.to_lowercase());
    }
    result
}
fn string(value: &LogValue) -> String {
    match value {
        LogValue::Text(value) | LogValue::Error(value) | LogValue::Json(value) => value.clone(),
        LogValue::Integer(value) => value.to_string(),
        LogValue::Number(value) => value.to_string(),
        LogValue::Bool(value) => value.to_string(),
        LogValue::Null => "null".into(),
        LogValue::Undefined => "undefined".into(),
    }
}
fn json(value: &LogValue) -> String {
    match value {
        LogValue::Text(value) => {
            let mut result = String::from("\"");
            for character in value.chars() {
                match character {
                    '\"' => result.push_str("\\\""),
                    '\\' => result.push_str("\\\\"),
                    '\n' => result.push_str("\\n"),
                    '\r' => result.push_str("\\r"),
                    '\t' => result.push_str("\\t"),
                    value if value < ' ' => result.push_str(&format!("\\u{:04x}", value as u32)),
                    value => result.push(value),
                }
            }
            result.push('\"');
            result
        }
        LogValue::Number(value) if !value.is_finite() => "null".into(),
        LogValue::Error(_) => "{}".into(),
        value => string(value),
    }
}
fn number(value: &LogValue) -> f64 {
    match value {
        LogValue::Number(value) => *value,
        LogValue::Integer(value) => *value as f64,
        LogValue::Null => 0.0,
        LogValue::Bool(value) => u8::from(*value).into(),
        LogValue::Text(value) => {
            if value.trim().is_empty() {
                0.0
            } else {
                value.trim().parse().unwrap_or(f64::NAN)
            }
        }
        _ => f64::NAN,
    }
}

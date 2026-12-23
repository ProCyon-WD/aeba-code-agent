//! 内置插件的声明和读取接口。声明不持有变量值、运行时上下文或授权。
use crate::Field;
use std::{env::VarError, ffi::OsString, io};

#[linkme::distributed_slice]
pub static CONSUMERS: [NativeDeclaration];

/// The linker catalog can install declarations, but must not give other crates
/// a reader bound to someone else's Cordis identity.
pub struct NativeDeclaration(&'static NativeConsumer);

impl NativeDeclaration {
    pub const fn new(consumer: &'static NativeConsumer) -> Self {
        Self(consumer)
    }

    pub fn owner(&self) -> &'static str {
        self.0.owner
    }

    pub fn fields(&self) -> Vec<Field> {
        (self.0.fields)()
    }

    /// A matching name alone cannot identify the declaring plugin.
    pub fn matches(&self, consumer: &NativeConsumer) -> bool {
        std::ptr::eq(self.0, consumer)
    }
}

/// Implemented by the host. Reading through a declaration always requires
/// a live registration for that exact consumer.
pub trait NativeReader: Sync {
    fn read(&self, consumer: &NativeConsumer, name: &str) -> io::Result<Option<OsString>>;
    fn integer(&self, consumer: &NativeConsumer, name: &str) -> io::Result<Option<u64>>;
}

/// Hosts link a single adapter. Neither an absent nor an ambiguous adapter
/// may turn an unavailable service into a seemingly unset variable.
#[linkme::distributed_slice]
pub static READERS: [&'static dyn NativeReader];

fn reader() -> io::Result<&'static dyn NativeReader> {
    match &READERS[..] {
        [reader] => Ok(*reader),
        [] => Err(io::ErrorKind::NotConnected.into()),
        _ => Err(io::ErrorKind::AlreadyExists.into()),
    }
}

pub struct NativeConsumer {
    owner: &'static str,
    fields: fn() -> Vec<Field>,
}

impl NativeConsumer {
    pub const fn new(owner: &'static str, fields: fn() -> Vec<Field>) -> Self {
        Self { owner, fields }
    }

    pub fn read(&self, name: &str) -> io::Result<Option<OsString>> {
        reader()?.read(self, name)
    }

    pub fn integer(&self, name: &str) -> io::Result<Option<u64>> {
        reader()?.integer(self, name)
    }

    pub fn var_os(&self, name: impl AsRef<str>) -> Option<OsString> {
        self.read(name.as_ref()).ok().flatten()
    }

    pub fn var(&self, name: impl AsRef<str>) -> Result<String, VarError> {
        self.var_os(name)
            .ok_or(VarError::NotPresent)?
            .into_string()
            .map_err(VarError::NotUnicode)
    }

    pub fn declared(&self, name: &str) -> bool {
        (self.fields)().iter().any(|field| field.name == name)
    }
}

/// Link the declaration, not a permission. The permission is granted in Cordis.
#[macro_export]
macro_rules! declare {
    ($owner:expr, $($field:expr),+ $(,)?) => {
        pub(crate) static ENVIRONMENT: $crate::native::NativeConsumer =
            $crate::native::NativeConsumer::new($owner, || vec![$($field),+]);
        #[$crate::linkme::distributed_slice($crate::native::CONSUMERS)]
        #[linkme(crate = $crate::linkme)]
        static ENVIRONMENT_DECLARATION: $crate::native::NativeDeclaration =
            $crate::native::NativeDeclaration::new(&ENVIRONMENT);
    };
}

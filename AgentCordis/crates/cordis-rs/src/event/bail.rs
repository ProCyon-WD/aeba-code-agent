/// Pure classification for Cordis serial/bail results. `false`, unit and None
/// continue; zero, empty strings and NaN are responses, matching TS isBailed.
pub trait BailValue {
    /// 判断此结果是否应当结束后续分发。
    fn is_bailed(&self) -> bool;
}

/// 显式表达继续查找还是立即返回的结果。
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Bail<T> {
    /// 继续调用后续监听器。
    Continue,
    /// 停止查找并使用携带的值。
    Return(T),
}
impl<T> BailValue for Bail<T> {
    fn is_bailed(&self) -> bool {
        matches!(self, Self::Return(_))
    }
}
impl BailValue for () {
    fn is_bailed(&self) -> bool {
        false
    }
}
impl BailValue for bool {
    fn is_bailed(&self) -> bool {
        *self
    }
}
impl<T: BailValue + ?Sized> BailValue for &T {
    fn is_bailed(&self) -> bool {
        (**self).is_bailed()
    }
}
impl<T: BailValue> BailValue for Option<T> {
    fn is_bailed(&self) -> bool {
        self.as_ref().is_some_and(BailValue::is_bailed)
    }
}
impl<T: BailValue + ?Sized> BailValue for std::sync::Arc<T> {
    fn is_bailed(&self) -> bool {
        (**self).is_bailed()
    }
}
impl<T: BailValue + ?Sized> BailValue for Box<T> {
    fn is_bailed(&self) -> bool {
        (**self).is_bailed()
    }
}
impl BailValue for str {
    fn is_bailed(&self) -> bool {
        true
    }
}
impl BailValue for String {
    fn is_bailed(&self) -> bool {
        true
    }
}
macro_rules! bailed_values { ($($kind:ty),* $(,)?) => { $(impl BailValue for $kind { fn is_bailed(&self) -> bool { true } })* }; }
bailed_values!(
    u8, u16, u32, u64, u128, usize, i8, i16, i32, i64, i128, isize, f32, f64, char
);

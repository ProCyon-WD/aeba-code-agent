use cordis_rs::{DispatchCallback, Event};
fn reuse<E: Event>(callback: DispatchCallback<E>) {
    drop(callback.call());
    drop(callback.call());
}
fn main() {}

use environment_management_contracts::native::{NativeConsumer, NativeReader, READERS};
use std::{ffi::OsString, io};

struct Unused;

impl NativeReader for Unused {
    fn read(&self, _: &NativeConsumer, _: &str) -> io::Result<Option<OsString>> {
        panic!("ambiguous host")
    }

    fn integer(&self, _: &NativeConsumer, _: &str) -> io::Result<Option<u64>> {
        panic!("ambiguous host")
    }
}

#[linkme::distributed_slice(READERS)]
static FIRST: &'static dyn NativeReader = &Unused;

#[linkme::distributed_slice(READERS)]
static SECOND: &'static dyn NativeReader = &Unused;

#[test]
fn multiple_adapters_never_select_an_arbitrary_host() {
    let consumer = NativeConsumer::new("example", Vec::new);
    let error = io::ErrorKind::AlreadyExists;
    assert_eq!(consumer.read("OPTION").unwrap_err().kind(), error);
    assert_eq!(consumer.integer("OPTION").unwrap_err().kind(), error);
}

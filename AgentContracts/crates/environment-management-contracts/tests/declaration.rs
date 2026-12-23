use cordis_rs::Service;
use environment_management_contracts::{
    EnvironmentProvider, EnvironmentRegistry, EnvironmentWriter, Field, Scope, declare,
    native::{CONSUMERS, NativeConsumer},
};
use std::io::ErrorKind;

const KEY: &str = "TEST_ENVIRONMENT_OPTION";
declare!(
    "example",
    Field::new(KEY).integer(1..=8, 2).writable(Scope::Temporary)
);

#[test]
fn declaration_preserves_its_source_and_consumer_identity() {
    let [entry] = &CONSUMERS[..] else {
        panic!("expected one declaration")
    };
    assert_eq!(entry.owner(), "example");
    assert!(entry.matches(&ENVIRONMENT));
    let duplicate = NativeConsumer::new("example", || vec![Field::new(KEY)]);
    assert!(!entry.matches(&duplicate));
    let fields = entry.fields();
    let field = &fields[0];
    assert_eq!(field.name, KEY);
    assert_eq!(field.source().file(), file!());
    assert_eq!(field.integer.as_ref().unwrap().default, 2);
    assert!(field.can_write(Scope::Temporary));
    assert!(!field.can_write(Scope::User));
    assert!(!field.can_write(Scope::System));
}

#[test]
fn a_declaration_alone_cannot_read_the_environment() {
    assert!(ENVIRONMENT.declared(KEY));
    assert!(!ENVIRONMENT.declared("PATH"));
    assert_eq!(
        ENVIRONMENT.read(KEY).unwrap_err().kind(),
        ErrorKind::NotConnected
    );
    assert_eq!(
        ENVIRONMENT.integer(KEY).unwrap_err().kind(),
        ErrorKind::NotConnected
    );
    assert_eq!(ENVIRONMENT.var_os("PATH"), None);
}

#[test]
fn service_names_are_stable() {
    assert_eq!(EnvironmentRegistry::NAME, "codeagent.environment.registry");
    assert_eq!(EnvironmentProvider::NAME, "codeagent.environment.provider");
    assert_eq!(EnvironmentWriter::NAME, "codeagent.environment.writer");
}

use super::model::Source;
use quote::ToTokens;
use std::collections::BTreeSet;
use std::fmt::Write;

pub(super) fn code(source: &Source) -> String {
    let mut code = String::from("// Generated from the checked Cordis plan. Do not edit.\n");
    let name_check = "\
         const fn cordis_same_name(a: &str, b: &str) -> bool {\n\
         let (a, b) = (a.as_bytes(), b.as_bytes());\n\
         if a.len() != b.len() { return false; }\n\
         let mut i = 0; while i < a.len() { if a[i] != b[i] { return false; } i += 1; } true\n}\n";
    let used: BTreeSet<_> = source
        .plan
        .plugins
        .iter()
        .filter(|p| source.active(p))
        .flat_map(|p| {
            p.requires
                .iter()
                .map(|d| d.service.get_ref())
                .chain(p.provides.iter().map(|s| s.service.get_ref()))
        })
        .chain(source.plan.external.iter().map(|s| s.service.get_ref()))
        .collect();
    if !used.is_empty() {
        code.push_str(name_check);
    }
    for name in used {
        let ty = contract_path(source, name);
        writeln!(code, "const _: () = assert!(cordis_same_name(<{ty} as cordis_rs::Service>::NAME, {name:?}), \"Cordis plan Service::NAME mismatch\");").unwrap();
    }
    code.push_str("pub(crate) fn inject(id: &str, realm: impl Fn(&str, &str) -> cordis_rs::ServiceRealm) -> cordis_rs::InjectSpec {\nlet _ = &realm;\nmatch id {\n");
    let mut plugins: Vec<_> = source
        .plan
        .plugins
        .iter()
        .filter(|p| source.active(p))
        .collect();
    plugins.sort_by_key(|p| p.id.get_ref());
    for plugin in plugins {
        writeln!(
            code,
            "{:?} => cordis_rs::InjectSpec::none()",
            plugin.id.get_ref()
        )
        .unwrap();
        for dep in &plugin.requires {
            let ty = contract_path(source, dep.service.get_ref());
            let method = if dep.optional { "optional" } else { "require" };
            if dep.realm == "root" {
                writeln!(code, ".{method}::<{ty}>()").unwrap();
            } else {
                writeln!(code, ".{method}_in::<{ty}>(realm({:?}, {:?})).expect(\"Cordis plan realm must belong to this service\")", dep.service.get_ref(), dep.realm).unwrap();
            }
        }
        code.push_str(",\n");
    }
    code.push_str("_ => panic!(\"unknown or disabled Cordis plan plugin: {id}\"),\n}\n}\n");
    code
}

fn contract_path(source: &Source, name: &str) -> String {
    syn::parse_str::<syn::TypePath>(source.plan.contracts[name].get_ref())
        .expect("graph validation checked the contract path")
        .into_token_stream()
        .to_string()
}

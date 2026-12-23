// guide:start static-plan
fn main() {
    println!("cargo:rerun-if-changed=cordis-plan.toml"); // 计划变化后重新检查
    let output = std::path::PathBuf::from(std::env::var_os("OUT_DIR").unwrap());
    cordis_build::generate("cordis-plan.toml", output.join("dependencies.rs"))
        .unwrap_or_else(|error| panic!("Cordis dependency check failed:\n{error}")); // 检查失败则中止应用构建
}
// guide:end static-plan

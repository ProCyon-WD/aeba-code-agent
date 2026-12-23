use cordis_rs::Service;
use tool_execution_contracts::ToolRuntimeService;

#[test]
fn runtime_service_has_a_stable_name() {
    assert_eq!(ToolRuntimeService::NAME, "codeagent.tool.runtime");
}

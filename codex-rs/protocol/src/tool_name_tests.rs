use super::ToolName;
use pretty_assertions::assert_eq;

#[test]
fn display_keeps_plain_tool_names_unchanged() {
    assert_eq!(ToolName::plain("exec_command").to_string(), "exec_command");
}

#[test]
fn display_inserts_a_separator_for_plain_namespaces() {
    assert_eq!(ToolName::namespaced("web", "run").to_string(), "web.run");
    assert_eq!(
        ToolName::namespaced("exec_command", "exec_command").to_string(),
        "exec_command.exec_command"
    );
}

#[test]
fn display_preserves_prefix_namespaces() {
    assert_eq!(
        ToolName::namespaced("functions.", "echo").to_string(),
        "functions.echo"
    );
    assert_eq!(
        ToolName::namespaced("extension/", "echo").to_string(),
        "extension/echo"
    );
    assert_eq!(
        ToolName::namespaced("mcp__sample__", "alpha").to_string(),
        "mcp__sample__alpha"
    );
    assert_eq!(
        ToolName::namespaced("test_namespace::", "tool").to_string(),
        "test_namespace::tool"
    );
}

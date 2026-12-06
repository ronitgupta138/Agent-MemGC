use agent_memgc::budget::{estimate_instruction_tokens, BudgetConfig};

#[test]
fn empty_instruction_returns_zero_budget() {
    let report = estimate_instruction_tokens("   \n\t ", BudgetConfig { max_tokens: 100 });
    assert_eq!(report.estimated_tokens, 0);
    assert_eq!(report.line_count, 0);
    assert_eq!(report.word_count, 0);
    assert!(!report.over_budget);
}

#[test]
fn small_instruction_stays_within_budget() {
    let content = "# Rules\nAlways run tests before committing.";
    let report = estimate_instruction_tokens(content, BudgetConfig { max_tokens: 512 });
    assert_eq!(report.line_count, 2);
    assert!(report.estimated_tokens > 0);
    assert!(!report.over_budget);
    assert!(report.utilization < 1.0);
}

#[test]
fn oversized_instruction_flags_overflow() {
    let content = "word ".repeat(200);
    let report = estimate_instruction_tokens(&content, BudgetConfig { max_tokens: 50 });
    assert!(report.over_budget);
    assert!(report.utilization > 1.0);
}

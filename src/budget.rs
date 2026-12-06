//! Token budget estimation for AI agent instruction files.

/// Configuration for instruction token budget checks.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BudgetConfig {
    /// Maximum allowed estimated tokens before flagging overflow.
    pub max_tokens: usize,
}

impl Default for BudgetConfig {
    fn default() -> Self {
        Self { max_tokens: 4096 }
    }
}

/// Summary report produced by [`estimate_instruction_tokens`].
#[derive(Debug, Clone, PartialEq)]
pub struct BudgetReport {
    pub estimated_tokens: usize,
    pub max_tokens: usize,
    pub line_count: usize,
    pub word_count: usize,
    pub utilization: f64,
    pub over_budget: bool,
}

/// Estimates token usage for an instruction file using character and word heuristics.
pub fn estimate_instruction_tokens(content: &str, config: BudgetConfig) -> BudgetReport {
    let trimmed = content.trim();
    if trimmed.is_empty() {
        return BudgetReport {
            estimated_tokens: 0,
            max_tokens: config.max_tokens,
            line_count: 0,
            word_count: 0,
            utilization: 0.0,
            over_budget: false,
        };
    }

    let line_count = trimmed.lines().count();
    let word_count = trimmed.split_whitespace().count();
    let char_estimate = trimmed.chars().count().div_ceil(4);
    let word_estimate = (word_count * 4).div_ceil(3);
    let estimated_tokens = char_estimate.max(word_estimate);

    let utilization = if config.max_tokens == 0 {
        1.0
    } else {
        estimated_tokens as f64 / config.max_tokens as f64
    };

    BudgetReport {
        estimated_tokens,
        max_tokens: config.max_tokens,
        line_count,
        word_count,
        utilization,
        over_budget: estimated_tokens > config.max_tokens,
    }
}

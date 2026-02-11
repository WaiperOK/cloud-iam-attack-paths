#[derive(Debug, Clone, PartialEq)]
pub struct Finding {
    pub score: f64,
    pub level: &'static str,
    pub summary: &'static str,
}

pub fn evaluate(text: &str) -> Finding {
    let t = text.to_lowercase();
    let mut score = 0.1;
    if t.contains("admin") { score += 0.2; }
    if t.contains("token") || t.contains("secret") { score += 0.25; }
    if t.contains("public") || t.contains("internet") { score += 0.2; }
    if score > 1.0 { score = 1.0; }
    let level = if score >= 0.75 { "critical" } else if score >= 0.5 { "high" } else if score >= 0.3 { "medium" } else { "low" };
    Finding { score, level, summary: "Evaluates IAM signals and emits deterministic risk findings for path prioritization." }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn risky_scores_higher() {
        let safe = evaluate("internal note");
        let risky = evaluate("public admin token leaked");
        assert!(risky.score > safe.score);
    }
}

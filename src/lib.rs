use anyhow::{Result, anyhow};
use serde::{Deserialize, Serialize};

/// 감역의 최종 판결
#[derive(Debug, Serialize, Deserialize, PartialEq)]
pub enum ReviewVerdict {
    Approve,
    Reject(String), // 반려 사유 포함
}

pub struct Gamyeok {
    pub name: String,
}

impl Gamyeok {
    pub fn new() -> Self {
        Self { name: "Gamyeok".to_string() }
    }

    /// 코드 변경 사항을 검토하여 판결을 내림
    pub fn review_code(&self, diff: &str, blueprint_id: &str) -> Result<ReviewVerdict> {
        println!("[Gamyeok] Reviewing code diff for Blueprint: {}...", blueprint_id);
        
        // 정적 분석 및 설계 정합성 검사 시뮬레이션
        if diff.contains("FIXME") || diff.contains("todo!") {
            let reason = "Incomplete code: FIXME/todo found in diff.".to_string();
            println!("  ❌ Verdict: REJECTED - {}", reason);
            return Ok(ReviewVerdict::Reject(reason));
        }

        if diff.len() > 10000 {
            let reason = "Diff too large: Violation of atomic change principle.".to_string();
            println!("  ❌ Verdict: REJECTED - {}", reason);
            return Ok(ReviewVerdict::Reject(reason));
        }

        println!("  ✅ Verdict: APPROVED. Code aligns with architectural intent.");
        Ok(ReviewVerdict::Approve)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_reviewer_rejection() {
        let reviewer = Gamyeok::new();
        let bad_diff = "fn fix_leak() { todo!(); }";
        let result = reviewer.review_code(bad_diff, "BP-001").unwrap();
        assert!(matches!(result, ReviewVerdict::Reject(_)));
    }

    #[test]
    fn test_reviewer_approval() {
        let reviewer = Gamyeok::new();
        let good_diff = "fn fix_leak() { println!(\"fixed\"); }";
        let result = reviewer.review_code(good_diff, "BP-001").unwrap();
        assert_eq!(result, ReviewVerdict::Approve);
    }
}

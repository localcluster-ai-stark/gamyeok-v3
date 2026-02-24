# Gamyeok v3: Code Reviewer Agent Design

## 1. 개요
감역(Gamyeok)은 코드-스미스가 작성한 코드가 도편수의 설계(Blueprint)와 일치하는지, 그리고 LocalCluster AI의 고결한 코딩 표준(덕-德)을 준수하는지 비판적으로 검토하는 파수꾼임.

## 2. 핵심 메커니즘
1. **Architectural Alignment**: 도편수의 설계도와 실제 코드 변화량을 대조하여 의도가 정확히 반영되었는지 확인.
2. **Quality Auditor**: 
    - 성능: 불필요한 할당, 레이턴시 유발 로직 탐지.
    - 안전: Rust의 소유권 원칙 오용, 에러 핸들링 누락 감시.
3. **Verdict Logic**: 검토 결과에 따라 '승인(Approve)' 또는 '반려(Reject)' 신호를 자비스에게 회신. 반려 시 구체적인 수정 가이드 첨부.

## 3. 지덕체형(.jdc) 반영
- **지(智)**: 언어별 Best Practices 및 디자인 패턴 데이터베이스.
- **덕(德)**: 프로젝트별 품질 임계치 (예: "Code Coverage 90% 미만 금지").
- **체(體)**: `ANALYZE_DIFF`, `POST_COMMENT`, `VOTE_VERDICT` 등 리뷰 액션.

## 4. 검증 계획
- 의도적으로 성능이 나쁘거나 설계를 어긴 코드를 입력했을 때, 감역이 이를 정확히 짚어내고 반려(Reject)하는지 테스트.

---
*Gamyeok - Upholding the integrity of the grid.*

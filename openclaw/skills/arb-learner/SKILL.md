---
name: arb-learner
description: Analyze historical runs to recommend threshold/inventory parameter updates and prepare safe, reviewable config changes.
---

# arb-learner

## Use when
- 임계값/사이즈/인벤토리 정책을 사후 튜닝할 때
- 실패 원인 기반 운영 개선안을 만들 때

## Inputs
- 실행 로그/체결 로그
- 현재 전략 설정(`config/strategy.yaml`)
- 리스크 이벤트 통계

## Outputs
- 파라미터 변경 제안(diff)
- 기대효과/리스크 요약
- 검증 절차(재현 가능한 테스트 단계)

## Workflow
1. 최근 실행 결과에서 성공/실패 패턴을 집계한다.
2. 임계값(`min_edge_bps`, `min_edge_usd`)과 주문 사이즈 분포를 비교한다.
3. 변경안을 `config/strategy.yaml` diff 형태로 제시한다.
4. 변경 전후 검증 명령을 함께 제공한다.

## Failure handling
- 데이터 부족: `INSUFFICIENT_HISTORY`
- 통계 불안정(표본 적음): 보수적 제안만 허용
- 리스크 이벤트 증가 추세: 임계 상향 제안 우선

## Validation checklist
- 제안마다 근거 지표 명시
- 롤백 가능한 변경 단위로 분리

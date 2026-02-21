---
name: arb-brain
description: Detect arbitrage opportunities from Core executable prices and EVM quotes using bps+USD dual thresholds and inventory-aware sizing.
---

# arb-brain

## Use when
- 아비트라지 기회 탐지 로직을 구현/튜닝할 때
- 비용모델/임계값 정책을 조정할 때

## Inputs
- Core side executable price (VWAP)
- EVM side quote/effective price
- fee/gas/slippage buffer
- inventory state
- thresholds: `min_edge_bps`, `min_edge_usd`

## Outputs
- `Opportunity`
  - direction
  - recommendedSize
  - expectedPnlUsd
  - expectedEdgeBps
  - deadline

## Workflow
1. 양방향(Core->EVM, EVM->Core) 순이익을 각각 계산한다.
2. 비용(수수료/가스/버퍼)을 차감한 순엣지를 산출한다.
3. 재고 한도와 리스크 제한을 반영해 사이즈를 클램프한다.
4. bps+USD 이중 임계값을 통과한 경우에만 기회를 발행한다.

## Failure handling
- 입력 데이터 stale: `DATA_STALE`
- 리스크 한도 초과: `RISK_LIMIT_BLOCK`
- 양방향 모두 임계 미달: `NO_ACTION`

## Validation checklist
- 양방향 계산 일관성 확인
- 임계값 미달 시 기회 미발행
- 재고 부족 시 사이즈 축소 동작 확인

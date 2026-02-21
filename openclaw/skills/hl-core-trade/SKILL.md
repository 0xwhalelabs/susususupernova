---
name: hl-core-trade
description: Implement and validate HyperCore spot order construction/execution conventions (asset id mapping, expiry, and basic safety checks).
---

# hl-core-trade

## Use when
- HyperCore spot 주문 생성/검증 로직을 구현할 때
- spot asset id 규칙(`10000 + spotIndex`)을 적용할 때
- `expiresAfter` 기반 지연 주문 보호를 추가할 때

## Inputs
- `spotIndex: number`
- `isBuy: boolean`
- `size: string`
- `limitPx: string`
- `expiresAfterMs: number`

## Outputs
- 검증된 `CoreOrder`
- 정규화된 asset id

## Workflow
1. `services/core_trade/src/index.ts`의 `toSpotAssetId`를 사용해 asset id를 구성한다.
2. 주문 파라미터를 `CoreOrder` 스키마에 맞춰 직렬화한다.
3. 만료시간(`expiresAfterMs`)이 전략 허용 범위인지 검사한다.
4. 실행 실패 코드별 재시도/중단 분기를 리턴한다.

## Failure handling
- 잘못된 spot index: `INVALID_ASSET_INDEX`
- size/price 포맷 오류: `INVALID_ORDER_PARAMS`
- 만료시간 정책 위반: `ORDER_EXPIRY_POLICY_VIOLATION`

## Validation checklist
- `spotIndex=0`에서 asset id `10000` 생성 확인
- 음수/비정상 파라미터 차단
- 주문 만료정책 테스트 케이스 포함

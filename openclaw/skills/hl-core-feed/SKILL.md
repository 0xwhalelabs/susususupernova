---
name: hl-core-feed
description: Build and operate HyperCore market-data ingestion for l2Book/allMids, including VWAP-by-size calculation and stale-data guards.
---

# hl-core-feed

## Use when
- HyperCore WS feed 로직을 구현/수정할 때
- `l2Book` 기반 체결가능가(VWAP)를 계산할 때
- stale 데이터 감지 정책을 점검할 때

## Inputs
- `symbols: string[]`
- `targetSizes: number[]`
- `staleMs: number` (default `500`)

## Outputs
- `bookStateBySymbol`
- `vwapBySymbolAndSize` (`buy_vwap`, `sell_vwap`)
- `staleFlags`

## Workflow
1. `services/core_feed/src/index.ts`의 VWAP 계산 유틸을 사용/확장한다.
2. HyperCore `l2Book` 이벤트를 표준화된 내부 포맷으로 변환한다.
3. size별 VWAP를 계산하고 depth 부족 시 오류를 명시적으로 반환한다.
4. 마지막 업데이트 시각 기준으로 stale 플래그를 계산한다.
5. 결과를 엔진이 소비할 수 있는 구조로 노출한다.

## Failure handling
- depth 부족: `INSUFFICIENT_DEPTH`
- 메시지 간극/시퀀스 불일치: `BOOK_SEQUENCE_ERROR`
- stale 초과: `DATA_STALE`

## Validation checklist
- 정상 depth에서 VWAP 계산 성공
- depth 부족에서 예외 발생 확인
- stale 임계값 초과 시 플래그 활성화

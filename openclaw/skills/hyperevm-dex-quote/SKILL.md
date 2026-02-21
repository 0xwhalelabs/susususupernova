---
name: hyperevm-dex-quote
description: Produce HyperEVM DEX quote outputs (v3-first, v2-fallback) with effective price, gas estimate, and price-impact fields.
---

# hyperevm-dex-quote

## Use when
- HyperEVM DEX 견적 로직(v3/v2)을 구현/점검할 때
- 멀티 토큰 quote 결과를 엔진 입력으로 표준화할 때

## Inputs
- `tokenIn`, `tokenOut`
- `amountIn`
- `slippageBps`
- `preferV3: boolean`

## Outputs
- `QuoteResult { amountOut, gasEstimate, priceImpactBps }`
- `effectivePrice`

## Workflow
1. v3 quote 경로를 우선 시도한다.
2. v3 실패/미지원이면 v2 fallback 경로를 시도한다.
3. `services/evm_quote/src/index.ts`의 `effectivePrice`로 유효가격을 계산한다.
4. 결과를 공통 `QuoteResult` 포맷으로 반환한다.

## Failure handling
- amountOut=0: `NO_LIQUIDITY`
- RPC 시간초과: `RPC_TIMEOUT`
- v3/v2 모두 실패: `QUOTE_UNAVAILABLE`

## Validation checklist
- 정상 quote에서 amountOut/gas/effectivePrice 생성
- zero-output에서 예외 발생 확인
- fallback 분기 커버

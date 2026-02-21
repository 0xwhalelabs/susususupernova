# Codex 마스터 프롬프트 (HyperCore ↔ HyperEVM 아비트라지 봇)

아래 요구사항을 만족하는 모노레포를 구현해줘.
목표는 **Hyperliquid HyperCore spot** 과 **HyperEVM DEX spot** 간 동일 링크 토큰의 가격 괴리를 이용한 **인벤토리 기반 자동 아비트라지**다.

## 0) 핵심 원칙
- 실시간 실행 루프는 **결정론적(non-LLM)** 으로 작성.
- LLM/OpenClaw는 운영 자동화(분석/튜닝/리포트/PR 생성)에만 사용.
- 실시간 기회 포착 경로에서 브릿징은 제외하고, **사후 리밸런싱** 전용으로 사용.
- 기본 기준자산은 USDC.

## 1) 기술 스택
- `engine/`: Rust (tokio 기반, 저지연 실행)
- `services/`: TypeScript (Node 20+, viem/ethers)
- `openclaw/skills/`: TypeScript + SKILL.md
- 영속 저장: SQLite + Parquet(export)
- 로깅: 구조화 JSON 로그 (pino/tracing)

## 2) 리포지토리 구조
- `engine/`
  - `arb_engine/` : 기회탐지/사이징/실행 오케스트레이션
  - `risk_guard/` : 한도/서킷브레이커
- `services/`
  - `core_feed/` : HyperCore WS 수집(`allMids`, `l2Book`)
  - `core_trade/` : Hyperliquid exchange endpoint 주문/취소
  - `evm_quote/` : HyperSwap v2/v3 quote + multicall
  - `token_link/` : `spotMetaAndAssetCtxs` 기반 토큰 매핑
- `openclaw/skills/`
  - `hl-core-feed/`
  - `hl-core-trade/`
  - `hyperevm-dex-quote/`
  - `arb-brain/`
  - `arb-ops/`
  - `arb-learner/`
- `config/`
  - `tokens.allowlist.json`
  - `pools.allowlist.json`
  - `strategy.yaml`
  - `endpoints.yaml`
- `data/` (runtime 산출물)
- `docs/`
  - `runbook.md`
  - `risk.md`
  - `operations.md`

## 3) 기능 요구사항

### 3.1 Token Link Scout
- Hyperliquid info endpoint `spotMetaAndAssetCtxs` 호출 모듈 구현.
- 결과에서 아래를 추출/정규화:
  - symbol, token index, decimals, evmContract(link 정보), 상태 플래그
- 링크된 토큰만 후보 universe에 포함.
- USDC 등 예외 자산은 별도 `asset_type` 필드로 구분.
- 캐시 TTL, 백오프 재시도, 스키마 검증(zod or serde) 포함.

### 3.2 Core Market Feed
- WS 구독: `l2Book` 필수, `allMids` 선택.
- 각 토큰에 대해 depth 누적 기반 **사이즈별 체결가능 VWAP** 계산:
  - `buy_vwap(size)` / `sell_vwap(size)`
- 오더북 스냅샷/업데이트 시퀀스 정합성 체크.
- stale 데이터(예: 500ms 이상 무갱신) 감지 플래그.

### 3.3 EVM DEX Liquidity Scout
- HyperSwap v3 QuoterV2 경로 우선 구현 (`quoteExactInputSingle` 포함).
- v2 Router fallback 지원 (`getAmountsOut`).
- 복수 토큰 견적은 multicall 배치.
- 출력:
  - 예상 수령량, 유효 가격, 가격충격 bps, 추정 가스

### 3.4 Cost Modeler
- 총비용 모델 함수 구현:
  - Core 수수료(메이커/테이커)
  - EVM 풀 fee
  - 가스비(기본 + 혼잡도 계수)
  - 리밸런싱 예상비용(Core↔EVM)
  - 안전 마진(MEV/slippage buffer)

### 3.5 Arb Detector
- 입력: Core 체결가능가, EVM quote, 비용모델, 인벤토리 상태
- 출력: `Opportunity` 구조체
  - 방향(side_a/side_b)
  - 권장 사이즈
  - 기대 순이익(USD, bps)
  - 유효시간(deadline)
- 트리거 조건은 **이중 임계값**:
  - `min_edge_bps`
  - `min_edge_usd`

### 3.6 Execution Orchestrator
- 양시장 동시 실행(가능한 최소 지연으로 병렬 요청).
- 한쪽만 체결 시 즉시 헤지/역주문 시도.
- `expiresAfter`(Core) 적용으로 지연 주문 자동 무효화.
- idempotency key/nonce 추적.
- 실패코드 분류 및 재시도 정책(즉시/지수백오프/중단).

### 3.7 Risk Guard
- 전역/토큰별 제한:
  - max_notional_per_trade
  - max_position_per_token
  - max_daily_loss
  - max_slippage_bps
  - max_orders_per_minute
- 연속 실패 N회 또는 데이터 stale 시 **자동 중지**.
- 수동 킬스위치 API 제공.

### 3.8 Rebalancer
- 인벤토리 목표 범위(밴드) 기반 비긴급 리밸런싱.
- 거래 혼잡 시간대 회피, 비용 낮은 창에서 실행.
- 브릿지 진행상태 추적 및 타임아웃 알림.

## 4) 설정/환경변수
- `.env.example` 작성:
  - `HL_API_BASE`, `HL_WS_URL`
  - `HYPEREVM_RPC_URL`
  - `WALLET_PRIVATE_KEY` (로컬 개발 전용)
  - `QUOTER_V3_ADDRESS`, `ROUTER_V2_ADDRESS`
- 비밀정보는 절대 커밋 금지.
- 로컬키 대신 KMS/HSM 연동 인터페이스 추상화 제공.

## 5) 테스트 요구사항
- 단위테스트:
  - 비용모델
  - 기회탐지
  - 리스크룰
- 통합테스트:
  - 모의 오더북 + 모의 quoter로 end-to-end dry-run
- 회귀테스트:
  - 과거 스냅샷 리플레이로 임계값 변화 영향 확인
- 성능테스트:
  - p95 기회탐지 루프 지연 측정(목표: < 20ms, 로컬 기준)

## 6) 관측성(Observability)
- 메트릭:
  - quote_latency_ms
  - detect_loop_latency_ms
  - fill_ratio
  - hedge_failure_rate
  - pnl_realized/pnl_unrealized
- 대시보드 JSON 템플릿(Grafana) 제공.
- 에러는 원인코드 표준화(`DATA_STALE`, `RPC_LIMIT`, `PARTIAL_FILL`, ...)

## 7) 산출물 정의
- 실행 가능한 코드 + README
- `docs/runbook.md` (장애 대응 포함)
- `docs/risk.md` (리스크 파라미터 설명)
- `config/*.example` 기본값
- `Makefile`:
  - `make setup`
  - `make test`
  - `make lint`
  - `make run-paper`

## 8) 구현 순서 (반드시 순차)
1. token_link + config 스키마
2. core_feed VWAP 계산
3. evm_quote(v3→v2 fallback)
4. cost_model + arb_detector
5. execution_orchestrator + risk_guard
6. rebalancer
7. observability + docs + tests

## 9) 완료 기준(DoD)
- `make lint`, `make test` 통과
- paper mode에서 1시간 이상 무중단 동작
- 최소 3개 토큰에서 기회탐지/실행 로그 확인
- 리스크 이벤트(손실한도/데이터 stale) 강제 시나리오 통과


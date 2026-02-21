# susususupernova

Hyperliquid HyperCore ↔ HyperEVM 인벤토리 기반 아비트라지 봇의 초기 스캐폴드입니다.

## 구성
- `engine/arb_engine`: 실행 오케스트레이션 루프(Rust)
- `engine/risk_guard`: 리스크 룰 모델(Rust)
- `services/*`: 피드/거래/견적/토큰매핑 서비스(TypeScript)
- `openclaw/skills/*`: 운영 에이전트 스킬 정의
- `config/*`: 전략/엔드포인트/allowlist 예시 설정
- `docs/*`: 운영/리스크/복구 가이드

## 시작
```bash
make setup
make lint
make test
make run-paper
```

## 주의
- 이 저장소는 현재 **초기 골격**이며 실거래 전 기능 구현/보안 감사/키관리 체계가 필요합니다.

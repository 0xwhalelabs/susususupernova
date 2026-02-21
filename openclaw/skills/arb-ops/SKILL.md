---
name: arb-ops
description: Operate the bot safely in paper/live-like workflows with runbook checks, health verification, and incident triage steps.
---

# arb-ops

## Use when
- 배포 전/후 상태 점검을 수행할 때
- 장애 대응(runbook) 절차를 실행할 때

## Inputs
- 현재 설정 파일(`config/*.yaml|json`)
- 최근 실행 로그
- 리스크/장애 지표

## Outputs
- 운영 체크 결과(OK/WARN/FAIL)
- 즉시 조치 목록

## Workflow
1. `make lint`, `make test`, `make run-paper` 순으로 기본 건전성을 확인한다.
2. `docs/runbook.md`, `docs/operations.md`, `docs/risk.md`의 체크리스트를 따른다.
3. 실패 항목을 원인코드 기준으로 분류한다.
4. 재시작/중지/리밸런싱 등 후속 액션을 제안한다.

## Failure handling
- 테스트 실패: 배포 중지
- stale/partial fill 급증: paper 모드로 전환 제안
- 손실한도 임박: 리스크 컷오프 우선

## Validation checklist
- 3개 명령 연속 성공
- runbook 기반 복구 시나리오 점검

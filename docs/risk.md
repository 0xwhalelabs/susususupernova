# Risk Parameters (초기)

- `max_notional_per_trade`: 단일 주문 최대 명목.
- `max_position_per_token`: 토큰별 최대 보유.
- `max_daily_loss`: 일 손실 한도.
- `max_slippage_bps`: 허용 슬리피지 상한.
- `max_orders_per_minute`: 분당 주문 상한.

실거래 전 각 파라미터는 자본/유동성/체결률 기반 재보정이 필요합니다.

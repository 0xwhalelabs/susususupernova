export type QuoteResult = {
  amountOut: bigint;
  gasEstimate: bigint;
  priceImpactBps: number;
};

export function effectivePrice(amountIn: bigint, amountOut: bigint): number {
  if (amountOut === 0n) throw new Error("amountOut=0");
  return Number(amountIn) / Number(amountOut);
}

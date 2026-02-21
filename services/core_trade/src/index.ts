export type CoreOrder = {
  asset: number;
  isBuy: boolean;
  sz: string;
  limitPx: string;
  expiresAfterMs: number;
};

export function toSpotAssetId(spotIndex: number): number {
  return 10000 + spotIndex;
}

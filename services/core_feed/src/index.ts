export type BookLevel = { px: number; sz: number };

export function vwapFromLevels(levels: BookLevel[], targetSize: number): number {
  let remain = targetSize;
  let notional = 0;
  for (const lvl of levels) {
    if (remain <= 0) break;
    const take = Math.min(remain, lvl.sz);
    notional += take * lvl.px;
    remain -= take;
  }
  if (remain > 0) throw new Error("insufficient depth");
  return notional / targetSize;
}

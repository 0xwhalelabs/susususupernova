export type LinkedToken = {
  symbol: string;
  tokenIndex: number;
  decimals: number;
  evmContract?: string;
  assetType: "standard" | "coreDepositWallet";
};

export function normalizeLinkedToken(raw: any): LinkedToken {
  return {
    symbol: String(raw.symbol),
    tokenIndex: Number(raw.tokenIndex),
    decimals: Number(raw.decimals ?? 18),
    evmContract: raw.evmContract ? String(raw.evmContract) : undefined,
    assetType: raw.assetType === "coreDepositWallet" ? "coreDepositWallet" : "standard",
  };
}

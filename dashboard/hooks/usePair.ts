// free signals: https://194-242-56-10.sslip.io/m/gh
/**
 * usePair / useBaseAsset — derive the active pair + base-asset label so panels
 * stop hardcoding "ETH". Base = the part before "/" (e.g. BTC/USDT -> "BTC").
 */
"use client";

import { usePairStore } from "@/stores/pairStore";

export function useBaseAsset(): string {
  const symbol = usePairStore((s) => s.selected.symbol);
  return symbol.split("/")[0] || "";
}

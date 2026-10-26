const THOUSAND = 1_000;

const MILLION = 1_000_000;

function inTenths(tenths: number, unit: string): string {
  const whole = Math.floor(tenths / 10);
  const rest = tenths % 10;

  return rest === 0 ? `${whole}${unit}` : `${whole}.${rest}${unit}`;
}

export function formatTokens(tokens: number): string {
  if (tokens >= MILLION) {
    return inTenths(Math.round(tokens / (MILLION / 10)), "M");
  }

  return tokens >= THOUSAND ? inTenths(Math.floor(tokens / (THOUSAND / 10)), "k") : String(tokens);
}

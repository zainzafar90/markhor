/* reference, footnote, details couple distant blocks */
const COUPLED = /\]:|\[\^|<\/?details/i;

export function isCoupled(text: string): boolean {
  return COUPLED.test(text);
}

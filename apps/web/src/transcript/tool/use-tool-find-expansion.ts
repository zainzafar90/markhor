import { useState } from "react";

export function useToolFindExpansion(stepped: number): [boolean, () => void] {
  const [open, setOpen] = useState(stepped !== 0);
  const [seen, setSeen] = useState(stepped);

  /* find opens it like a click; it stays open */
  if (stepped !== seen) {
    setSeen(stepped);
    setOpen(open || stepped !== 0);
  }

  return [open, () => setOpen(!open)];
}

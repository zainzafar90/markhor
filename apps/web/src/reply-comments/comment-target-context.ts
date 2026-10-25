import { createContext } from "react";

/* the chat whose tray takes diff comments; null: no tray here */
export const CommentTargetContext = createContext<string | null>(null);

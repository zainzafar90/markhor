export type ChatGroupPayload = { text: string; attachments: string[]; imagesAsFiles: boolean };

export type ChatGroupSender = {
  armed: boolean;
  blocked: string | null;
  sending: boolean;
  /* null: the payload may go */
  refuse(payload: ChatGroupPayload): string | null;
  send(payload: ChatGroupPayload, onSent: () => void): void;
};

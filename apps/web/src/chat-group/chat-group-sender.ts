export type ChatGroupPayload = { text: string; attachments: string[]; imagesAsFiles: boolean };

export type ChatGroupSender = {
  armed: boolean;
  blocked: string | null;
  sending: boolean;
  send(payload: ChatGroupPayload, onSent: () => void): void;
};

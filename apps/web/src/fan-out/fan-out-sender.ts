export type FanOutPayload = { text: string; attachments: string[]; imagesAsFiles: boolean };

export type FanOutSender = {
  armed: boolean;
  blocked: string | null;
  sending: boolean;
  send(payload: FanOutPayload, onSent: () => void): void;
};

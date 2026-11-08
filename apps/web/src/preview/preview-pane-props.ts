export type PreviewPaneProps = {
  conversationId: string;
  intent: string | null;
  hidden: boolean;
  onIntentUsed(): void;
};
